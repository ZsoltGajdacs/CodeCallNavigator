//! Exercise the real on-disk interchange in an isolated, caller-owned directory.
use anyhow::{Context, Result, bail, ensure};
use codecallnavigator_core::{
    artifact::{
        AnalysisLock, Artifact,
        local_snapshots::{Retention, SnapshotIdentity, Store, WorkingPublication},
        storage::Captured,
    },
    store::SqliteStore,
};
use serde::Deserialize;
use serde_json::json;
use std::{path::PathBuf, sync::atomic::AtomicBool};

#[derive(Deserialize)]
struct Request {
    root: PathBuf,
    op: String,
    #[serde(default)]
    artifact: String,
}

pub(super) fn evaluate(input: &str) -> Result<String> {
    let request: Request = serde_json::from_str(input)?;
    ensure!(
        request.root.is_absolute() && request.root.is_dir(),
        "Expected an isolated project directory"
    );
    match request.op.as_str() {
        "retain" | "list" => revisions(&request),
        "publish" | "read" => library(&request),
        "store-write" | "store-read" => generation(&request),
        other => bail!("Unknown storage operation {other}"),
    }
}

fn library(request: &Request) -> Result<String> {
    // Captured::open locates the system library. Refuse an ambient user store
    // even if the caller forgot to supply the per-process override.
    let path = request.root.join("library");
    let store = Store::system()?;
    ensure!(
        store.root() == path,
        "Expected CODECALLNAVIGATOR_GRAPH_LIBRARY to point to the probe library"
    );
    if request.op == "publish" {
        let artifact = Artifact::from_bytes(request.artifact.as_bytes())?;
        let lock = AnalysisLock::acquire_in(&request.root, store)?;
        lock.publish_library(
            WorkingPublication {
                encoded: &artifact.encode()?,
                metadata: &json!({"writer":"rust", "version":1}),
                verified: None,
            },
            &AtomicBool::new(false),
        )?;
    }
    let capture = Captured::open(&request.root)?;
    let result = json!({
        "manifest": std::str::from_utf8(capture.manifest_bytes())?,
        "metadata": capture.analysis_metadata(),
        "artifact": capture.complete()?,
    });
    Ok(serde_json::to_string(&result)?)
}

fn generation(request: &Request) -> Result<String> {
    let store = if request.op == "store-write" {
        let artifact = Artifact::from_bytes(request.artifact.as_bytes())?;
        let graph = artifact.hydrate(&[("repo".to_owned(), request.root.canonicalize()?)])?;
        let store = SqliteStore::open(request.root.join("rust-store"))?;
        store.publish(&graph, &AtomicBool::new(false))?;
        store
    } else {
        let path = request.root.join("blood-store");
        ensure!(
            path.join("catalog.sqlite3").is_file(),
            "Missing Blood store"
        );
        SqliteStore::open(path)?
    };
    let graph = store.load_active()?.context("No active graph generation")?;
    Ok(serde_json::to_string(&graph)?)
}

fn revisions(request: &Request) -> Result<String> {
    let store = Store::at(request.root.join("library"));
    let common = request.root.join(".git");
    let commit = "0123456789012345678901234567890123456789";
    if request.op == "retain" {
        let identity = SnapshotIdentity {
            commit: commit.into(),
            project: "app".into(),
            analyzer: "rust".into(),
            selection: "main".into(),
        };
        let encoded = Artifact::from_bytes(request.artifact.as_bytes())?.encode()?;
        store.retain(
            &common,
            Retention {
                identity,
                encoded: &encoded,
            },
            &AtomicBool::new(false),
        )?;
    }
    let records = store.list(&common, commit, "app")?;
    for record in &records {
        store.capture(&common, record)?.complete()?;
    }
    Ok(serde_json::to_string(&records)?)
}
