use portolan::*;
use serde_json::{json, Map, Value};
use std::collections::BTreeSet;

fn invalid(message: &str) -> Error {
    Error::new("INVALID_REQUEST", message)
}

fn object(value: &Value) -> Result<&Map<String, Value>> {
    value.as_object().ok_or_else(|| invalid("expected object"))
}

fn required<'a>(value: &'a Map<String, Value>, key: &str) -> Result<&'a str> {
    value
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| invalid(&format!("{key} is required")))
}

fn optional(value: &Map<String, Value>, key: &str) -> Result<Option<String>> {
    match value.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(value)) => Ok(Some(value.clone())),
        _ => Err(invalid(&format!("{key} must be a string"))),
    }
}

fn graph(input: &Value) -> Result<CatalogGraph> {
    let input_object = object(input)?;
    CatalogGraph::from_value(input_object.get("graph").unwrap_or(input).clone())
}

fn edit(graph: &CatalogGraph, changes: Option<&Value>) -> Result<CatalogGraph> {
    let empty = Vec::new();
    let changes = match changes {
        None => &empty,
        Some(value) => value
            .as_array()
            .ok_or_else(|| invalid("changes must be an array"))?,
    };
    let mut editor = CatalogEditor::new(graph);
    for change in changes {
        let change = object(change)?;
        let kind = required(change, "kind")?;
        let key = required(change, "key")?;
        match kind {
            "set_field" => {
                let field = required(change, "field")?;
                let value = change
                    .get("value")
                    .cloned()
                    .ok_or_else(|| invalid("value is required"))?;
                editor.set_field(key, field, value)?;
            }
            "add_document" => {
                editor.add_document(ManagedDocument {
                    key: key.into(),
                    document: change
                        .get("document")
                        .and_then(Value::as_object)
                        .cloned()
                        .ok_or_else(|| invalid("document is required"))?,
                    parent_key: optional(change, "parent_key")?,
                    relation: optional(change, "relation")?.unwrap_or_else(|| "child".into()),
                    link_title: optional(change, "link_title")?,
                })?;
            }
            "remove_document" => {
                editor.remove_document(key)?;
            }
            "set_asset" => {
                editor.set_asset(
                    key,
                    required(change, "asset_key")?,
                    change
                        .get("asset")
                        .and_then(Value::as_object)
                        .cloned()
                        .ok_or_else(|| invalid("asset is required"))?,
                )?;
            }
            "remove_asset" => {
                editor.remove_asset(key, required(change, "asset_key")?)?;
            }
            "set_documentation" => {
                editor.set_documentation(DocumentationEntry {
                    owner_key: required(change, "owner_key")?.into(),
                    key: key.into(),
                    relation: required(change, "rel")?.into(),
                    content: required(change, "content")?.into(),
                    media_type: optional(change, "media_type")?
                        .unwrap_or_else(|| "text/markdown".into()),
                })?;
            }
            "remove_documentation" => {
                editor.remove_documentation(key)?;
            }
            _ => return Err(invalid("unsupported change")),
        }
    }
    Ok(editor.build())
}

fn authoring(operation: &str, input: &Value, profile_version: &str) -> Result<Value> {
    let input_object = object(input)?;
    let mut graph = graph(input)?;
    if operation != "plan_write" {
        graph = edit(&graph, input_object.get("changes"))?;
    }
    let prior_managed_keys = input_object
        .get("prior_managed_keys")
        .map(|value| serde_json::from_value(value.clone()))
        .transpose()
        .map_err(|error| invalid(&error.to_string()))?
        .unwrap_or_default();
    let key_prefix = optional(input_object, "key_prefix")?.unwrap_or_default();
    let plan = WritePlanner::plan(
        &graph,
        &PlanOptions {
            prior_managed_keys,
            key_prefix,
        },
    )?;
    if operation == "roundtrip" {
        return roundtrip(&plan, profile_version);
    }
    Ok(json!({
        "profile_version": profile_version,
        "spec_version": plan.spec_version,
        "operations": plan.operations.iter().map(|operation| match operation {
            Operation::Put { key, content } => json!({"kind":"put","key":key,"content":String::from_utf8_lossy(content)}),
            Operation::Delete { key } => json!({"kind":"delete","key":key}),
        }).collect::<Vec<_>>()
    }))
}

fn roundtrip(plan: &WritePlan, profile_version: &str) -> Result<Value> {
    let directory = std::env::temp_dir().join(format!(
        "portolan-c-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ));
    std::fs::create_dir_all(&directory)
        .map_err(|error| Error::new("WRITE_ERROR", error.to_string()))?;
    let result = (|| {
        for operation in &plan.operations {
            if let Operation::Put { key, content } = operation {
                let path = directory.join(key);
                if let Some(parent) = path.parent() {
                    std::fs::create_dir_all(parent)
                        .map_err(|error| Error::new("WRITE_ERROR", error.to_string()))?;
                }
                std::fs::write(path, content)
                    .map_err(|error| Error::new("WRITE_ERROR", error.to_string()))?;
            }
        }
        let mut documents = Vec::new();
        let mut documentation = Vec::new();
        for operation in &plan.operations {
            let Operation::Put { key, content } = operation else {
                continue;
            };
            if key.ends_with(".json") {
                let document = StacDocument::open_path(&directory.join(key))?;
                documents.push(json!({"key":key,"document":document.data}));
            } else {
                documentation.push(json!({"key":key,"content":String::from_utf8_lossy(content)}));
            }
        }
        let mut result = json!({"profile_version":profile_version,"documents":documents});
        if !documentation.is_empty() {
            result["documentation"] = json!(documentation);
        }
        Ok(result)
    })();
    let _ = std::fs::remove_dir_all(directory);
    result
}

fn transport() -> Result<Box<dyn Transport>> {
    #[cfg(feature = "http")]
    {
        Ok(Box::new(HttpTransport::new()?))
    }
    #[cfg(not(feature = "http"))]
    {
        Ok(Box::new(FileTransport))
    }
}

fn read(operation: &str, uri: &url::Url, transport: &dyn Transport) -> Result<Value> {
    let document = StacDocument::open(uri, transport)?;
    match operation {
        "document" => Ok(json!({"document":document.data})),
        "inspect" => Ok(json!({
            "type":document.document_type(),"id":document.id(),"title":document.title(),
            "description":document.description(),"stac_version":document.data.get("stac_version"),
            "stac_extensions":document.data.get("stac_extensions").cloned().unwrap_or(json!([]))
        })),
        "collections_tolerant" | "items_recursive_tolerant" => {
            let report = if operation == "collections_tolerant" {
                document.collections_with(transport, &TraversalOptions::tolerant())?
            } else {
                document.items_recursive_with(transport, &TraversalOptions::tolerant())?
            };
            Ok(json!({
                "profile_version": "1",
                "entries": report.values.iter().map(|value| {
                    json!({"id":value.id(),"uri":value.uri.as_str()})
                }).collect::<Vec<_>>(),
                "diagnostics": report.diagnostics.iter().map(|diagnostic| json!({
                    "code": diagnostic.code,
                    "reference": diagnostic.reference,
                    "parent_reference": diagnostic.parent_reference,
                    "operation": diagnostic.operation,
                    "message": diagnostic.message
                })).collect::<Vec<_>>(),
                "complete": report.complete
            }))
        }
        "children" | "collections" | "items" | "items_recursive" => {
            let documents = match operation {
                "children" => document.children(transport)?,
                "collections" => document.collections(transport)?,
                "items" => document.items(transport)?,
                _ => document.items_recursive(transport)?,
            };
            let mut entries = documents
                .iter()
                .map(|document| json!({"id":document.id(),"uri":document.uri.as_str()}))
                .collect::<Vec<_>>();
            entries.sort_by(|a, b| {
                (a["id"].as_str(), a["uri"].as_str()).cmp(&(b["id"].as_str(), b["uri"].as_str()))
            });
            Ok(json!({"entries":entries}))
        }
        "assets" => {
            let mut entries = document
                .assets()?
                .into_iter()
                .map(|asset| {
                    let mut extra = asset.raw.clone();
                    for key in ["href", "type", "roles", "title", "description"] {
                        extra.remove(key);
                    }
                    json!({"key":asset.key,"href":asset.href,"resolved_href":asset.resolved_href.as_str(),
                        "type":asset.raw.get("type"),"roles":asset.raw.get("roles").cloned().unwrap_or(json!([])),
                        "title":asset.raw.get("title"),"description":asset.raw.get("description"),"extra_fields":extra})
                })
                .collect::<Vec<_>>();
            entries.sort_by(|a, b| a["key"].as_str().cmp(&b["key"].as_str()));
            Ok(json!({"entries":entries}))
        }
        "links" => {
            let mut entries = document
                .links()?
                .into_iter()
                .map(|link| {
                    let mut extra = link.raw.clone();
                    for key in ["rel", "href", "type", "title"] {
                        extra.remove(key);
                    }
                    json!({"rel":link.rel,"href":link.href,"resolved_href":link.resolved_href.as_str(),
                        "type":link.raw.get("type"),"title":link.raw.get("title"),"extra_fields":extra})
                })
                .collect::<Vec<_>>();
            entries.sort_by(|a, b| {
                (a["rel"].as_str(), a["href"].as_str())
                    .cmp(&(b["rel"].as_str(), b["href"].as_str()))
            });
            Ok(json!({"entries":entries}))
        }
        _ => Err(Error::new("UNSUPPORTED_OPERATION", "not implemented")),
    }
}

fn validate(uri: &url::Url, transport: &dyn Transport) -> Result<Value> {
    let catalog = Catalog::open(uri, transport)?;
    let validation = validate_metadata(&catalog, transport)?;
    let errors = validation
        .findings
        .iter()
        .filter(|finding| finding.severity == ValidationSeverity::Error)
        .map(|finding| finding.code)
        .collect::<BTreeSet<_>>();
    let warnings = validation
        .findings
        .iter()
        .filter(|finding| finding.severity == ValidationSeverity::Warning)
        .map(|finding| finding.code)
        .collect::<BTreeSet<_>>();
    Ok(
        json!({"profile_version":"1","spec_version":validation.spec_version,
        "valid":errors.is_empty(),"errors":errors,"warnings":warnings}),
    )
}

pub(crate) fn run(value: Value) -> Result<Value> {
    let request = object(&value)?;
    if request.get("protocol_version").and_then(Value::as_str) != Some("1") {
        return Err(Error::new("UNSUPPORTED_PROTOCOL", "unsupported protocol"));
    }
    let operation = required(request, "operation")?;
    if matches!(operation, "plan_write" | "edit_plan" | "roundtrip") {
        if request.contains_key("uri") {
            return Err(invalid("write request contains uri"));
        }
        let profile_version = request
            .get("profile_version")
            .and_then(Value::as_str)
            .unwrap_or("1.1");
        if !matches!(profile_version, "1.1" | "1.2" | "1.3") {
            return Err(invalid("unsupported write profile version"));
        }
        return authoring(
            operation,
            request
                .get("input")
                .ok_or_else(|| invalid("input is required"))?,
            profile_version,
        );
    }
    if request.contains_key("input") {
        return Err(invalid("read request contains input"));
    }
    let uri =
        url::Url::parse(required(request, "uri")?).map_err(|error| invalid(&error.to_string()))?;
    let transport = transport()?;
    if operation == "validate_metadata" {
        validate(&uri, transport.as_ref())
    } else {
        read(operation, &uri, transport.as_ref())
    }
}
