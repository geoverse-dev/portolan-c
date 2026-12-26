//! C ABI boundary. All catalog behavior delegates to portolan-rust.
mod dispatch;
#[cfg(feature = "http")]
use portolan::HttpTransport;
use portolan::{
    Catalog, CatalogEditor, CatalogGraph, Operation, PlanOptions, Transport, WritePlan,
    WritePlanner,
};
use serde_json::{json, Value};
use std::{
    ffi::{c_char, CStr, CString},
    panic::{catch_unwind, AssertUnwindSafe},
    ptr,
};
#[no_mangle]
pub extern "C" fn ptl_abi_version() -> u32 {
    1
}
/// # Safety
/// request must point to a readable NUL-terminated string for this call.
/// out must point to writable pointer storage, not aliasing request.
/// Free a non-null output exactly once with ptl_string_free.
#[no_mangle]
pub unsafe extern "C" fn ptl_execute(request: *const c_char, out: *mut *mut c_char) -> i32 {
    if out.is_null() {
        return 1;
    }
    unsafe {
        *out = ptr::null_mut();
    }
    if request.is_null() {
        return 1;
    }
    let result = catch_unwind(AssertUnwindSafe(|| {
        let input = unsafe { CStr::from_ptr(request) };
        let response = match serde_json::from_slice::<Value>(input.to_bytes()) {
            Ok(v) => match dispatch::run(v) {
                Ok(v) => json!({"status":"ok","result":v}),
                Err(e) => json!({"status":"error","error":{"code":e.code}}),
            },
            Err(_) => json!({"status":"error","error":{"code":"INVALID_REQUEST"}}),
        };
        CString::new(response.to_string())
    }));
    match result {
        Ok(Ok(s)) => {
            unsafe {
                *out = s.into_raw();
            }
            0
        }
        Ok(Err(_)) => 2,
        Err(_) => 3,
    }
}
/// # Safety
/// p must be NULL or a live pointer returned by ptl_execute, freed once.
#[no_mangle]
pub unsafe extern "C" fn ptl_string_free(p: *mut c_char) {
    if !p.is_null() {
        drop(unsafe { CString::from_raw(p) });
    }
}

const PTL_INVALID_ARGUMENT: i32 = 1;
const PTL_ENCODING_ERROR: i32 = 2;
const PTL_INTERNAL_PANIC: i32 = 3;
const PTL_DOMAIN_ERROR: i32 = 4;

#[repr(C)]
pub struct ptl_catalog(Catalog);
#[repr(C)]
pub struct ptl_graph(CatalogGraph);
#[repr(C)]
pub struct ptl_editor(CatalogEditor);
#[repr(C)]
pub struct ptl_write_plan(WritePlan);

fn boundary(action: impl FnOnce() -> i32) -> i32 {
    catch_unwind(AssertUnwindSafe(action)).unwrap_or(PTL_INTERNAL_PANIC)
}

unsafe fn input_string<'a>(value: *const c_char) -> std::result::Result<&'a str, i32> {
    if value.is_null() {
        return Err(PTL_INVALID_ARGUMENT);
    }
    unsafe { CStr::from_ptr(value) }
        .to_str()
        .map_err(|_| PTL_ENCODING_ERROR)
}

unsafe fn output_string(value: &str, out: *mut *mut c_char) -> i32 {
    if out.is_null() {
        return PTL_INVALID_ARGUMENT;
    }
    unsafe { *out = ptr::null_mut() };
    match CString::new(value) {
        Ok(value) => {
            unsafe { *out = value.into_raw() };
            0
        }
        Err(_) => PTL_ENCODING_ERROR,
    }
}

#[no_mangle]
/// # Safety
/// `uri` is a NUL-terminated UTF-8 string. `out` points to writable handle storage.
pub unsafe extern "C" fn ptl_catalog_open(uri: *const c_char, out: *mut *mut ptl_catalog) -> i32 {
    boundary(|| {
        if out.is_null() {
            return PTL_INVALID_ARGUMENT;
        }
        unsafe { *out = ptr::null_mut() };
        let uri = match unsafe { input_string(uri) } {
            Ok(value) => value,
            Err(status) => return status,
        };
        let uri = match url::Url::parse(uri) {
            Ok(value) => value,
            Err(_) => return PTL_DOMAIN_ERROR,
        };
        let transport: Box<dyn Transport> = if uri.scheme() == "file" {
            Box::new(portolan::FileTransport)
        } else {
            #[cfg(feature = "http")]
            {
                match HttpTransport::new() {
                    Ok(value) => Box::new(value),
                    Err(_) => return PTL_DOMAIN_ERROR,
                }
            }
            #[cfg(not(feature = "http"))]
            {
                return PTL_DOMAIN_ERROR;
            }
        };
        match Catalog::open(&uri, transport.as_ref()) {
            Ok(value) => {
                unsafe { *out = Box::into_raw(Box::new(ptl_catalog(value))) };
                0
            }
            Err(_) => PTL_DOMAIN_ERROR,
        }
    })
}

#[no_mangle]
/// # Safety
/// `catalog` is a live catalog handle. `out` points to writable string storage.
pub unsafe extern "C" fn ptl_catalog_id(catalog: *const ptl_catalog, out: *mut *mut c_char) -> i32 {
    boundary(|| {
        if catalog.is_null() {
            return PTL_INVALID_ARGUMENT;
        }
        let value = unsafe { &*catalog }.0.id().unwrap_or("");
        unsafe { output_string(value, out) }
    })
}

#[no_mangle]
/// # Safety
/// `catalog` is a live catalog handle. `out` points to writable string storage.
pub unsafe extern "C" fn ptl_catalog_document_json(
    catalog: *const ptl_catalog,
    out: *mut *mut c_char,
) -> i32 {
    boundary(|| {
        if catalog.is_null() {
            return PTL_INVALID_ARGUMENT;
        }
        let value = match serde_json::to_string(&unsafe { &*catalog }.0.data) {
            Ok(value) => value,
            Err(_) => return PTL_DOMAIN_ERROR,
        };
        unsafe { output_string(&value, out) }
    })
}

#[no_mangle]
/// # Safety
/// `catalog` is null or a live handle that has not been freed.
pub unsafe extern "C" fn ptl_catalog_free(catalog: *mut ptl_catalog) {
    if !catalog.is_null() {
        drop(unsafe { Box::from_raw(catalog) });
    }
}

#[no_mangle]
/// # Safety
/// `value` is NUL-terminated UTF-8 JSON. `out` points to writable handle storage.
pub unsafe extern "C" fn ptl_graph_from_json(
    value: *const c_char,
    out: *mut *mut ptl_graph,
) -> i32 {
    boundary(|| {
        if out.is_null() {
            return PTL_INVALID_ARGUMENT;
        }
        unsafe { *out = ptr::null_mut() };
        let value = match unsafe { input_string(value) } {
            Ok(value) => value,
            Err(status) => return status,
        };
        let value = match serde_json::from_str(value) {
            Ok(value) => value,
            Err(_) => return PTL_DOMAIN_ERROR,
        };
        match CatalogGraph::from_value(value) {
            Ok(value) => {
                unsafe { *out = Box::into_raw(Box::new(ptl_graph(value))) };
                0
            }
            Err(_) => PTL_DOMAIN_ERROR,
        }
    })
}

#[no_mangle]
/// # Safety
/// `graph` is null or a live handle that has not been freed.
pub unsafe extern "C" fn ptl_graph_free(graph: *mut ptl_graph) {
    if !graph.is_null() {
        drop(unsafe { Box::from_raw(graph) });
    }
}

#[no_mangle]
/// # Safety
/// `graph` is live. `out` points to writable handle storage.
pub unsafe extern "C" fn ptl_editor_new(graph: *const ptl_graph, out: *mut *mut ptl_editor) -> i32 {
    boundary(|| {
        if graph.is_null() || out.is_null() {
            return PTL_INVALID_ARGUMENT;
        }
        unsafe { *out = Box::into_raw(Box::new(ptl_editor(CatalogEditor::new(&(*graph).0)))) };
        0
    })
}

#[no_mangle]
/// # Safety
/// `editor` is live. String arguments are NUL-terminated UTF-8 and remain valid for the call.
pub unsafe extern "C" fn ptl_editor_set_field_json(
    editor: *mut ptl_editor,
    key: *const c_char,
    field: *const c_char,
    value: *const c_char,
) -> i32 {
    boundary(|| {
        if editor.is_null() {
            return PTL_INVALID_ARGUMENT;
        }
        let key = match unsafe { input_string(key) } {
            Ok(value) => value,
            Err(status) => return status,
        };
        let field = match unsafe { input_string(field) } {
            Ok(value) => value,
            Err(status) => return status,
        };
        let value = match unsafe { input_string(value) }
            .ok()
            .and_then(|value| serde_json::from_str(value).ok())
        {
            Some(value) => value,
            None => return PTL_DOMAIN_ERROR,
        };
        match unsafe { &mut *editor }.0.set_field(key, field, value) {
            Ok(_) => 0,
            Err(_) => PTL_DOMAIN_ERROR,
        }
    })
}

#[no_mangle]
/// # Safety
/// `editor` is live. `out` points to writable handle storage.
pub unsafe extern "C" fn ptl_editor_build(
    editor: *const ptl_editor,
    out: *mut *mut ptl_graph,
) -> i32 {
    boundary(|| {
        if editor.is_null() || out.is_null() {
            return PTL_INVALID_ARGUMENT;
        }
        unsafe { *out = Box::into_raw(Box::new(ptl_graph((*editor).0.build()))) };
        0
    })
}

#[no_mangle]
/// # Safety
/// `editor` is null or a live handle that has not been freed.
pub unsafe extern "C" fn ptl_editor_free(editor: *mut ptl_editor) {
    if !editor.is_null() {
        drop(unsafe { Box::from_raw(editor) });
    }
}

#[no_mangle]
/// # Safety
/// `graph` is live. Optional strings are NUL-terminated UTF-8. `out` is writable.
pub unsafe extern "C" fn ptl_write_plan_create(
    graph: *const ptl_graph,
    prior_managed_keys_json: *const c_char,
    key_prefix: *const c_char,
    out: *mut *mut ptl_write_plan,
) -> i32 {
    boundary(|| {
        if graph.is_null() || out.is_null() {
            return PTL_INVALID_ARGUMENT;
        }
        unsafe { *out = ptr::null_mut() };
        let prior = if prior_managed_keys_json.is_null() {
            Vec::new()
        } else {
            match unsafe { input_string(prior_managed_keys_json) }
                .ok()
                .and_then(|value| serde_json::from_str(value).ok())
            {
                Some(value) => value,
                None => return PTL_DOMAIN_ERROR,
            }
        };
        let prefix = if key_prefix.is_null() {
            String::new()
        } else {
            match unsafe { input_string(key_prefix) } {
                Ok(value) => value.into(),
                Err(status) => return status,
            }
        };
        match WritePlanner::plan(
            &unsafe { &*graph }.0,
            &PlanOptions {
                prior_managed_keys: prior,
                key_prefix: prefix,
            },
        ) {
            Ok(value) => {
                unsafe { *out = Box::into_raw(Box::new(ptl_write_plan(value))) };
                0
            }
            Err(_) => PTL_DOMAIN_ERROR,
        }
    })
}

#[no_mangle]
/// # Safety
/// `plan` is null or a live plan handle.
pub unsafe extern "C" fn ptl_write_plan_len(plan: *const ptl_write_plan) -> u64 {
    if plan.is_null() {
        0
    } else {
        unsafe { &*plan }.0.operations.len() as u64
    }
}

#[no_mangle]
/// # Safety
/// `plan` is live. All output pointers refer to writable storage.
pub unsafe extern "C" fn ptl_write_plan_operation(
    plan: *const ptl_write_plan,
    index: u64,
    kind: *mut i32,
    key: *mut *mut c_char,
    content: *mut *mut c_char,
) -> i32 {
    boundary(|| {
        if plan.is_null() || kind.is_null() || key.is_null() || content.is_null() {
            return PTL_INVALID_ARGUMENT;
        }
        unsafe {
            *key = ptr::null_mut();
            *content = ptr::null_mut();
        }
        let operation = match unsafe { &*plan }.0.operations.get(index as usize) {
            Some(value) => value,
            None => return PTL_INVALID_ARGUMENT,
        };
        let (operation_kind, operation_key, operation_content) = match operation {
            Operation::Put { key, content } => (
                1,
                key.as_str(),
                Some(String::from_utf8_lossy(content).into_owned()),
            ),
            Operation::Delete { key } => (2, key.as_str(), None),
        };
        if unsafe { output_string(operation_key, key) } != 0 {
            return PTL_ENCODING_ERROR;
        }
        if let Some(value) = operation_content {
            if unsafe { output_string(&value, content) } != 0 {
                unsafe { ptl_string_free(*key) };
                unsafe { *key = ptr::null_mut() };
                return PTL_ENCODING_ERROR;
            }
        }
        unsafe { *kind = operation_kind };
        0
    })
}

#[no_mangle]
/// # Safety
/// `plan` is null or a live handle that has not been freed.
pub unsafe extern "C" fn ptl_write_plan_free(plan: *mut ptl_write_plan) {
    if !plan.is_null() {
        drop(unsafe { Box::from_raw(plan) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    unsafe fn take_string(value: *mut c_char) -> String {
        let text = unsafe { CStr::from_ptr(value) }
            .to_str()
            .unwrap()
            .to_string();
        unsafe { ptl_string_free(value) };
        text
    }

    #[test]
    fn execute_and_string_ownership() {
        let request = CString::new("{").unwrap();
        let mut output = ptr::null_mut();
        assert_eq!(unsafe { ptl_execute(request.as_ptr(), &mut output) }, 0);
        assert!(unsafe { take_string(output) }.contains("INVALID_REQUEST"));
        assert_eq!(
            unsafe { ptl_execute(ptr::null(), &mut output) },
            PTL_INVALID_ARGUMENT
        );
        assert_eq!(
            unsafe { ptl_execute(request.as_ptr(), ptr::null_mut()) },
            PTL_INVALID_ARGUMENT
        );
        unsafe { ptl_string_free(ptr::null_mut()) };
    }

    #[test]
    fn opaque_graph_editor_and_plan_lifecycle() {
        let graph_json = CString::new(
            r##"{"spec_version":"0.3.0","documents":[{"key":"catalog.json","document":{"type":"Catalog","stac_version":"1.1.0","id":"demo","title":"Demo","description":"Demo"}}],"documentation":[{"owner_key":"catalog.json","key":"README.md","rel":"describedby","content":"# Demo\n"},{"owner_key":"catalog.json","key":"AGENTS.md","rel":"agents","content":"# Agents\n"}]}"##,
        )
        .unwrap();
        let mut graph = ptr::null_mut();
        assert_eq!(
            unsafe { ptl_graph_from_json(graph_json.as_ptr(), &mut graph) },
            0
        );
        let mut editor = ptr::null_mut();
        assert_eq!(unsafe { ptl_editor_new(graph, &mut editor) }, 0);
        let key = CString::new("catalog.json").unwrap();
        let field = CString::new("title").unwrap();
        let value = CString::new(r#""After""#).unwrap();
        assert_eq!(
            unsafe {
                ptl_editor_set_field_json(editor, key.as_ptr(), field.as_ptr(), value.as_ptr())
            },
            0
        );
        let mut edited = ptr::null_mut();
        assert_eq!(unsafe { ptl_editor_build(editor, &mut edited) }, 0);
        let prior = CString::new(r#"["old.json"]"#).unwrap();
        let prefix = CString::new("").unwrap();
        let mut plan = ptr::null_mut();
        assert_eq!(
            unsafe { ptl_write_plan_create(edited, prior.as_ptr(), prefix.as_ptr(), &mut plan) },
            0
        );
        assert_eq!(unsafe { ptl_write_plan_len(plan) }, 4);
        let mut kind = 0;
        let mut operation_key = ptr::null_mut();
        let mut content = ptr::null_mut();
        assert_eq!(
            unsafe {
                ptl_write_plan_operation(plan, 0, &mut kind, &mut operation_key, &mut content)
            },
            0
        );
        assert_eq!(kind, 1);
        assert_eq!(unsafe { take_string(operation_key) }, "AGENTS.md");
        unsafe { ptl_string_free(content) };
        assert_eq!(
            unsafe {
                ptl_write_plan_operation(plan, 2, &mut kind, &mut operation_key, &mut content)
            },
            0
        );
        assert_eq!(unsafe { take_string(operation_key) }, "catalog.json");
        assert!(unsafe { take_string(content) }.contains("After"));
        assert_eq!(
            unsafe {
                ptl_write_plan_operation(plan, 9, &mut kind, &mut operation_key, &mut content)
            },
            PTL_INVALID_ARGUMENT
        );
        unsafe {
            ptl_write_plan_free(plan);
            ptl_graph_free(edited);
            ptl_editor_free(editor);
            ptl_graph_free(graph);
        }
    }

    #[test]
    fn catalog_handle_reads_local_metadata() {
        let directory =
            std::env::temp_dir().join(format!("portolan-c-test-{}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        let path = directory.join("catalog.json");
        std::fs::write(&path, r#"{"type":"Catalog","id":"demo"}"#).unwrap();
        let uri = CString::new(url::Url::from_file_path(&path).unwrap().as_str()).unwrap();
        let mut catalog = ptr::null_mut();
        assert_eq!(unsafe { ptl_catalog_open(uri.as_ptr(), &mut catalog) }, 0);
        let mut output = ptr::null_mut();
        assert_eq!(unsafe { ptl_catalog_id(catalog, &mut output) }, 0);
        assert_eq!(unsafe { take_string(output) }, "demo");
        assert_eq!(
            unsafe { ptl_catalog_document_json(catalog, &mut output) },
            0
        );
        assert!(unsafe { take_string(output) }.contains("Catalog"));
        unsafe { ptl_catalog_free(catalog) };
        std::fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn native_api_rejects_invalid_arguments() {
        let mut output = ptr::null_mut();
        assert_eq!(
            unsafe { ptl_catalog_id(ptr::null(), &mut output) },
            PTL_INVALID_ARGUMENT
        );
        assert_eq!(
            unsafe { ptl_graph_from_json(ptr::null(), ptr::null_mut()) },
            PTL_INVALID_ARGUMENT
        );
        assert_eq!(
            unsafe { ptl_editor_new(ptr::null(), ptr::null_mut()) },
            PTL_INVALID_ARGUMENT
        );
        assert_eq!(unsafe { ptl_write_plan_len(ptr::null()) }, 0);
        unsafe {
            ptl_catalog_free(ptr::null_mut());
            ptl_graph_free(ptr::null_mut());
            ptl_editor_free(ptr::null_mut());
            ptl_write_plan_free(ptr::null_mut());
        }
    }

    #[test]
    fn execute_selects_write_profile_1_3() {
        let response = dispatch::run(json!({
            "protocol_version": "1",
            "operation": "plan_write",
            "profile_version": "1.3",
            "input": {
                "spec_version": "0.3.0",
                "documents": [{
                    "key": "catalog.json",
                    "document": {
                        "type": "Catalog",
                        "id": "demo",
                        "stac_version": "1.1.0",
                        "title": "Demo",
                        "description": "Demo"
                    }
                }],
                "documentation": [
                    {"owner_key":"catalog.json","key":"README.md","rel":"describedby","content":"# Demo\n"},
                    {"owner_key":"catalog.json","key":"AGENTS.md","rel":"agents","content":"# Agents\n"}
                ]
            }
        }))
        .unwrap();
        assert_eq!(response["profile_version"], "1.3");
    }

    #[test]
    fn execute_reports_tolerant_traversal_diagnostics() {
        let directory =
            std::env::temp_dir().join(format!("portolan-c-tolerant-{}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        let path = directory.join("catalog.json");
        std::fs::write(
            &path,
            r#"{"type":"Catalog","id":"root","links":[{"rel":"child","href":"missing.json"}]}"#,
        )
        .unwrap();
        let response = dispatch::run(json!({
            "protocol_version": "1",
            "operation": "collections_tolerant",
            "uri": url::Url::from_file_path(&path).unwrap().as_str()
        }))
        .unwrap();
        assert_eq!(response["profile_version"], "1");
        assert_eq!(response["complete"], false);
        assert_eq!(response["diagnostics"][0]["code"], "NOT_FOUND");
        std::fs::remove_dir_all(directory).unwrap();
    }
}
