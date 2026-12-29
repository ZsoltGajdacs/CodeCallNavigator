//! Versioned, one-shot Cargo analysis worker.
mod extract;
mod workspace;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use std::{fs, io, path::PathBuf};

const VERSION: u32 = 1;
const FACTS_VERSION: u32 = 2;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    version: u32,
    manifest: PathBuf,
    #[serde(default)]
    features: Vec<String>,
    #[serde(default)]
    no_default_features: bool,
    target_triple: Option<String>,
    #[serde(default)]
    locked: bool,
}

fn main() -> Result<()> {
    let request_path = std::env::args_os()
        .nth(1)
        .context("Expected worker request file")?;
    let request: Request = serde_json::from_reader(fs::File::open(request_path)?)?;
    ensure!(
        matches!(request.version, VERSION | FACTS_VERSION),
        "Unsupported Rust worker request version"
    );
    let result = workspace::analyze(request)?;
    serde_json::to_writer(io::stdout().lock(), &result)?;
    Ok(())
}
