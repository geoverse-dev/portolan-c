//! C ABI boundary. All catalog behavior delegates to portolan-rust.
mod dispatch;
use std::{ffi::{c_char, CStr, CString}, panic::{catch_unwind, AssertUnwindSafe}, ptr};
use serde_json::{json, Value};
#[no_mangle]
pub extern "C" fn ptl_abi_version() -> u32 { 1 }
/// # Safety
/// request must point to a readable NUL-terminated string for this call.
/// out must point to writable pointer storage, not aliasing request.
/// Free a non-null output exactly once with ptl_string_free.
#[no_mangle]
pub unsafe extern "C" fn ptl_execute(request: *const c_char, out: *mut *mut c_char) -> i32 {
    if out.is_null() { return 1; }
    unsafe { *out = ptr::null_mut(); }
    if request.is_null() { return 1; }
    let result = catch_unwind(AssertUnwindSafe(|| {
        let input = unsafe { CStr::from_ptr(request) };
        let response = match serde_json::from_slice::<Value>(input.to_bytes()) {
            Ok(v) => match dispatch::run(v) {
                Ok(v) => json!({"status":"ok","result":v}),
                Err(e) => json!({"status":"error","error":{"code":e.code,"message":e.message}}),
            },
            Err(e) => json!({"status":"error","error":{"code":"INVALID_REQUEST","message":e.to_string()}}),
        };
        CString::new(response.to_string())
    }));
    match result {
        Ok(Ok(s)) => { unsafe { *out = s.into_raw(); } 0 },
        Ok(Err(_)) => 2,
        Err(_) => 3,
    }
}
/// # Safety
/// p must be NULL or a live pointer returned by ptl_execute, freed once.
#[no_mangle]
pub unsafe extern "C" fn ptl_string_free(p: *mut c_char) {
    if !p.is_null() { drop(unsafe { CString::from_raw(p) }); }
}
