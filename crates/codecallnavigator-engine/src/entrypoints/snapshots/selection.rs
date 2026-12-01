//! Resolve snapshot selections within an owned checkout before any analyzer runs.
use crate::entrypoints::analysis;
use anyhow::{Context, Result, ensure};
use codecallnavigator_core::{
    discovery::{self, BuildTarget, CargoOptions, configure_cargo},
    protocol::SnapshotTarget,
};
use serde::Serialize;
use std::path::{Component, Path, PathBuf};

// Keep the existing lease key encoding for legacy path requests.
#[derive(Serialize)]
#[serde(untagged)]
pub(in crate::entrypoints) enum Selection {
    Paths(Vec<PathBuf>),
    Exact(Vec<SnapshotTarget>),
    Configured {
        selection: Box<Self>,
        cargo: CargoOptions,
    },
}

impl Selection {
    pub(in crate::entrypoints) fn from_request(
        paths: Vec<PathBuf>,
        exact: Option<Vec<SnapshotTarget>>,
        cargo: Option<CargoOptions>,
    ) -> Result<Self> {
        let selection = if let Some(exact) = exact {
            ensure!(
                paths.is_empty(),
                "Cannot combine snapshot paths and exact targets"
            );
            Self::Exact(exact)
        } else {
            Self::Paths(paths)
        };
        Ok(match cargo {
            Some(cargo) => Self::Configured {
                selection: Box::new(selection),
                cargo,
            },
            None => selection,
        })
    }

    pub(super) fn normalize(self) -> Result<Self> {
        match self {
            Self::Paths(mut paths) => {
                for path in &paths {
                    require_relative(path)?;
                }
                paths.sort();
                paths.dedup();
                Ok(Self::Paths(paths))
            }
            Self::Exact(targets) => normalize_targets(targets).map(Self::Exact),
            Self::Configured {
                selection,
                mut cargo,
            } => {
                cargo.normalize()?;
                Ok(Self::Configured {
                    selection: Box::new(selection.normalize()?),
                    cargo,
                })
            }
        }
    }

    pub(super) fn resolve(self, checkout: &Path, revision: &str) -> Result<Vec<BuildTarget>> {
        match self {
            Self::Paths(paths) => {
                for path in &paths {
                    ensure!(
                        checkout.join(path).canonicalize()?.starts_with(checkout),
                        "Snapshot target resolves outside its project"
                    );
                }
                let selected = analysis::select_targets(checkout, paths)?;
                ensure!(!selected.is_empty(), "No analysis targets in this revision");
                Ok(selected)
            }
            Self::Exact(targets) => targets
                .into_iter()
                .map(|target| {
                    resolve_exact(checkout, &target).with_context(|| {
                        format!(
                            "Cannot resolve selected {} target {} in revision {revision}",
                            target.kind,
                            target.path.display()
                        )
                    })
                })
                .collect(),
            Self::Configured { selection, cargo } => {
                let mut targets = selection.resolve(checkout, revision)?;
                configure_cargo(&mut targets, Some(cargo))?;
                Ok(targets)
            }
        }
    }
}

fn normalize_targets(mut targets: Vec<SnapshotTarget>) -> Result<Vec<SnapshotTarget>> {
    ensure!(
        !targets.is_empty(),
        "Select at least one exact snapshot target"
    );
    for target in &mut targets {
        target.path = normalize_exact_path(&target.path)?;
        normalize_cargo_options(target)?;
    }
    targets.sort();
    targets.dedup();
    ensure!(
        !targets
            .windows(2)
            .any(|pair| pair[0].path == pair[1].path && pair[0].kind == pair[1].kind),
        "Duplicate exact snapshot target with conflicting options"
    );
    Ok(targets)
}

fn normalize_cargo_options(target: &mut SnapshotTarget) -> Result<()> {
    let Some(cargo) = &mut target.cargo else {
        return Ok(());
    };
    cargo.normalize()?;
    ensure!(
        target.language == "rust" && target.kind == "cargo",
        "Cargo options require a Cargo build"
    );
    if *cargo == CargoOptions::default() {
        target.cargo = None;
    }
    Ok(())
}

fn require_relative(path: &Path) -> Result<()> {
    ensure!(
        path.components()
            .all(|part| matches!(part, Component::Normal(_) | Component::CurDir)),
        "Snapshot targets must be project-relative paths without parent traversal"
    );
    Ok(())
}

fn normalize_exact_path(path: &Path) -> Result<PathBuf> {
    require_relative(path).with_context(|| format!("Invalid exact target {}", path.display()))?;
    ensure!(
        !path.as_os_str().is_empty() && !path.as_os_str().as_encoded_bytes().contains(&0),
        "Exact snapshot paths must be nonempty and contain no NUL bytes"
    );
    let relative = path
        .components()
        .filter(|part| *part != Component::CurDir)
        .collect::<PathBuf>();
    Ok(if relative.as_os_str().is_empty() {
        PathBuf::from(".")
    } else {
        relative
    })
}

fn resolve_exact(checkout: &Path, target: &SnapshotTarget) -> Result<BuildTarget> {
    let path = checkout.join(&target.path);
    let canonical = path.canonicalize().context("Target path is unavailable")?;
    ensure!(
        canonical == path,
        "Target path is redirected in the checkout"
    );
    discovery::rediscover_exact(&BuildTarget {
        path: canonical,
        kind: target.kind.clone(),
        language: target.language.clone(),
        label: String::new(),
        cargo: target.cargo.clone(),
    })
}
