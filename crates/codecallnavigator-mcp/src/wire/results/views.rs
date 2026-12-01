//! Result shapes for the generation-bound connection-view selections.
use super::{array, boolean, integers, strings};
use anyhow::{Context, Result, ensure};
use serde_json::Value;

pub(super) fn binding(request: &Value, result: &Value) -> Result<()> {
    let selection = request["selection"]["kind"]
        .as_str()
        .context("Missing view selection")?;
    match (request["kind"].as_str(), selection) {
        (Some("entry_points"), "overview") => {
            boolean(result, "metadata_available")?;
            array(result, "entries")?;
            array(result, "snapshot_nodes")?;
            array(result, "snapshot_edges")?;
            Ok(())
        }
        (Some("entry_points"), "catalog") => {
            boolean(result, "metadata_available")?;
            array(result, "rows")?;
            integers(result, &["total_rows"])?;
            boolean(result, "more")
        }
        (Some("entry_points"), "focus") => nullable_object(result, "focus"),
        (Some("entry_points"), "search") => {
            boolean(result, "metadata_available")?;
            array(result, "hits")?;
            boolean(result, "complete")?;
            boolean(result, "more")
        }
        (Some("invocation_boundaries"), "overview") => {
            array(result, "regions")?;
            array(result, "snapshot_edges")?;
            Ok(())
        }
        (Some("invocation_boundaries"), "catalog") => {
            array(result, "regions")?;
            integers(result, &["total_regions"])?;
            boolean(result, "more")
        }
        (Some("invocation_boundaries"), "detail") => nullable_object(result, "region"),
        (Some("invocation_boundaries"), "neighborhood") => {
            nullable_object(result, "region")?;
            integers(result, &["eligible_members"])
        }
        (Some("architecture_boundaries"), "overview") => {
            for field in ["candidates", "groups", "evidence", "gaps"] {
                array(result, field)?;
            }
            integers(result, &["ruleset_version", "total_evidence"])?;
            strings(result, &["message"])?;
            boolean(result, "auto_available")?;
            ensure!(
                result
                    .get("selected")
                    .is_some_and(|value| value.is_null() || value.is_string()),
                "CLI result omitted a valid selected architecture style"
            );
            Ok(())
        }
        (Some("architecture_boundaries"), "detail") => {
            nullable_object(result, "group")?;
            integers(result, &["total_members"])?;
            architecture_evidence(result)
        }
        (Some("architecture_boundaries"), "evidence") => architecture_evidence(result),
        _ => anyhow::bail!("Unsupported CLI view response selection"),
    }
}

fn nullable_object(result: &Value, field: &str) -> Result<()> {
    ensure!(
        result
            .get(field)
            .is_some_and(|value| value.is_null() || value.is_object()),
        "CLI result omitted a valid {field}"
    );
    Ok(())
}

fn architecture_evidence(result: &Value) -> Result<()> {
    array(result, "evidence")?;
    integers(result, &["total_evidence"])?;
    boolean(result, "more")
}
