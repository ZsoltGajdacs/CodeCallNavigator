use anyhow::{Context, Result, ensure};
use serde_json::{Map, Value, json};
use std::{collections::BTreeMap, path::Path};

pub struct Scope {
    pub project: String,
    pub roots: Vec<(String, String)>,
}

impl Scope {
    pub fn take(tool: &str, arguments: &mut Map<String, Value>) -> Result<Self> {
        let project = serde_json::from_value::<String>(
            arguments.remove("project").context("project is required")?,
        )
        .context("project must be a string")?;
        absolute_path(&project).context("Invalid project")?;
        let roots = match arguments.remove("roots") {
            Some(roots) => {
                ensure!(supports_roots(tool), "This tool does not accept roots");
                linked_roots(roots)?
            }
            None => Vec::new(),
        };
        Ok(Self { project, roots })
    }
}

pub fn add_to_schema(tool: &str, schema: &mut Value) {
    let schema = schema.as_object_mut().expect("tool object schema");
    let properties = schema.entry("properties").or_insert_with(|| json!({}));
    properties["project"] = json!({
        "type":"string",
        "description":"Absolute path of the project to use for this request."
    });
    if supports_roots(tool) {
        properties["roots"] = json!({
            "type":"object",
            "description":"Optional named linked roots. Use the same map for related calls.",
            "additionalProperties":{"type":"string"}
        });
    }
    schema
        .entry("required")
        .or_insert_with(|| json!([]))
        .as_array_mut()
        .expect("array of required tool fields")
        .push(json!("project"));
}

fn supports_roots(tool: &str) -> bool {
    !matches!(tool, "discover_builds" | "prepare_graph_snapshot")
}

fn linked_roots(value: Value) -> Result<Vec<(String, String)>> {
    let roots = serde_json::from_value::<BTreeMap<String, String>>(value)
        .context("roots must map names to absolute paths")?;
    for (name, path) in &roots {
        ensure!(
            !name.is_empty()
                && name != "repo"
                && name
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-')),
            "Invalid linked root name: {name}"
        );
        absolute_path(path).with_context(|| format!("Invalid path for linked root {name}"))?;
    }
    Ok(roots.into_iter().collect())
}

fn absolute_path(path: &str) -> Result<()> {
    super::text(path)?;
    ensure!(
        !path.contains('\0') && Path::new(path).is_absolute(),
        "Expected an absolute path without NUL bytes"
    );
    Ok(())
}
