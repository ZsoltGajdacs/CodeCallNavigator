//! Exercise the public comparison APIs on the same saved bytes as Blood.
use anyhow::{Result, bail};
use codecallnavigator_core::artifact::{
    self, Artifact, comparison_changes::Comparison, difference, impact,
};
use diffy::{DiffOptions, Line};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize)]
struct Request {
    op: String,
    before: String,
    after: String,
    changes: Vec<Change>,
}

#[derive(Deserialize)]
struct Change {
    path: String,
    status: String,
    old_start: u32,
    old_count: u32,
    unresolved: Option<String>,
}

impl From<Change> for impact::Change {
    fn from(change: Change) -> Self {
        Self {
            path: change.path,
            status: change.status,
            old_start: change.old_start,
            old_count: change.old_count,
            unresolved: change.unresolved,
        }
    }
}

// The core source renderer is private. Use its pinned diffy dependency and
// compare raw lines, including their original terminators and range offsets.
fn hunks(before: &str, after: &str) -> Value {
    let patch = DiffOptions::new().create_patch(before, after);
    Value::Array(
        patch
            .hunks()
            .iter()
            .map(|hunk| {
                let old = hunk.old_range();
                let new = hunk.new_range();
                let lines: Vec<_> = hunk
                    .lines()
                    .iter()
                    .map(|line| {
                        let (kind, text) = match *line {
                            Line::Context(text) => ("context", text),
                            Line::Insert(text) => ("insert", text),
                            Line::Delete(text) => ("delete", text),
                        };
                        json!({"kind": kind, "text": text})
                    })
                    .collect();
                json!({"before": {"start": old.start(), "count": old.len()},
               "after": {"start": new.start(), "count": new.len()}, "lines": lines})
            })
            .collect(),
    )
}

pub(super) fn evaluate(input: &str) -> Result<Value> {
    let request: Request = serde_json::from_str(input)?;
    if request.op == "hunks" {
        return Ok(hunks(&request.before, &request.after));
    }
    let before = Artifact::from_bytes(request.before.as_bytes())?;
    if request.op == "impact" {
        let changes = request.changes.into_iter().map(Into::into).collect();
        return Ok(serde_json::to_value(impact::preview(&before, changes)?)?);
    }
    let after = Artifact::from_bytes(request.after.as_bytes())?;
    Ok(match request.op.as_str() {
        "compare" => serde_json::to_value(artifact::compare(&before, &after)?)?,
        "difference" => serde_json::to_value(difference::compare(&before, &after)?)?,
        "rows" => {
            let result = Comparison::new(&before, &after)?;
            json!({"changes": result.changes, "entry_point_search_complete": result.entry_point_search_complete})
        }
        _ => bail!("Unknown comparison probe operation"),
    })
}
