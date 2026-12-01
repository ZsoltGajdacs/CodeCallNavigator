//! Configuration observation and cached classification stay with the CLI backend.
use super::Loaded;
use codecallnavigator_core::{
    architecture::{self, LayerAssignments, Selection},
    query::{self, Error},
};
use serde_json::{Value, json};
use std::{path::Path, sync::Arc};

#[derive(Clone)]
pub(super) struct Resolved {
    selection: Selection,
    signature: String,
    assignments: Option<Arc<LayerAssignments>>,
}

pub(super) fn architecture(
    loaded: &Loaded,
    selection: Option<Selection>,
    configuration_root: Option<&Path>,
) -> query::Result<Value> {
    let resolved = resolve(loaded, selection, configuration_root)?;
    Ok(json!({
        "selection": resolved.selection,
        "signature": resolved.signature,
        "assignments": resolved.assignments,
    }))
}

fn automatic(root: &Path) -> Selection {
    if root.join(".codecallnavigator/layers.yml").is_file()
        || root.join(".interactive-review/layers.yml").is_file()
    {
        Selection::Repository
    } else {
        Selection::None
    }
}

fn resolve(
    loaded: &Loaded,
    selection: Option<Selection>,
    configuration_root: Option<&Path>,
) -> query::Result<Resolved> {
    let root =
        configuration_root.unwrap_or(&loaded.roots.last().expect("project root is appended").1);
    let selection = selection.unwrap_or_else(|| automatic(root));
    if selection == Selection::None {
        return Ok(Resolved {
            selection,
            signature: "None".into(),
            assignments: None,
        });
    }
    let config = architecture::load_readonly(root, selection).map_err(layer_error)?;
    let signature = serde_json::to_string(&(
        selection,
        &config.config,
        &config.origin,
        &config.config.root,
    ))
    .map_err(layer_error)?;
    if let Some(cached) = loaded
        .layers
        .lock()
        .map_err(layer_error)?
        .as_ref()
        .filter(|cached| cached.signature == signature)
    {
        return Ok(cached.clone());
    }
    let assignments = architecture::classify(&loaded.graph()?.data, &config.config, config.origin)
        .map_err(layer_error)?;
    let resolved = Resolved {
        selection,
        signature,
        assignments: Some(Arc::new(assignments)),
    };
    *loaded.layers.lock().map_err(layer_error)? = Some(resolved.clone());
    Ok(resolved)
}

fn layer_error(error: impl std::fmt::Display) -> Error {
    Error::new("architecture_unavailable", error.to_string())
}
