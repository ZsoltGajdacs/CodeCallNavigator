//! Cargo owns workspace membership. Discovery does not resolve or compile dependencies.
use super::cargo_tool_command;
use super::process::{ProcessLogs, check_cancel, run_process_with_timeout};
use crate::process_ownership::CleanupFailure;
use anyhow::{Context, Result, ensure};
use codecallnavigator_core::discovery::{self, BuildDiscovery, BuildIdentity};
use serde::Deserialize;
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
    time::{Duration, Instant},
};

const CARGO_DISCOVERY_BUDGET: Duration = Duration::from_secs(20);
const CARGO_PROBE_TIMEOUT: Duration = Duration::from_secs(5);

pub fn discover_builds(project: &Path, cancel: &AtomicBool) -> Result<BuildDiscovery> {
    let mut result = BuildDiscovery::from_targets(discovery::discover(project)?);
    let manifests = result
        .targets
        .iter()
        .filter(|target| target.is_cargo())
        .map(|target| target.path.clone())
        .collect::<BTreeSet<_>>();
    if manifests.is_empty() {
        return Ok(result);
    }

    let logs = tempfile::tempdir().context("Cannot create Cargo discovery workspace")?;
    let inspection = inspect_workspaces(
        &manifests,
        &mut result.default_selection,
        logs.path(),
        cancel,
    );
    if inspection
        .as_ref()
        .is_err_and(|error| error.is::<CleanupFailure>())
    {
        let retained = logs.keep();
        inspection.with_context(|| {
            format!(
                "Retained Cargo discovery workspace at {}",
                retained.display()
            )
        })?;
    } else {
        logs.close()
            .context("Cannot remove Cargo discovery workspace")?;
        inspection?;
    }
    Ok(result)
}

fn inspect_workspaces(
    manifests: &BTreeSet<PathBuf>,
    defaults: &mut BTreeSet<BuildIdentity>,
    logs: &Path,
    cancel: &AtomicBool,
) -> Result<()> {
    let deadline = Instant::now() + CARGO_DISCOVERY_BUDGET;
    let mut ordered = manifests.iter().collect::<Vec<_>>();
    ordered.sort_by_key(|path| path.components().count());
    let mut inspected = BTreeSet::new();

    for manifest in ordered {
        check_cancel(cancel)?;
        if inspected.contains(manifest) {
            continue;
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            break;
        }
        match load_metadata(manifest, logs, cancel, remaining.min(CARGO_PROBE_TIMEOUT)) {
            Ok(metadata) => metadata.apply_membership(manifests, defaults, &mut inspected),
            Err(error) if error.is::<CleanupFailure>() => return Err(error),
            // Unavailable Cargo or invalid manifests remain explicitly selectable.
            Err(_) => check_cancel(cancel)?,
        }
    }
    Ok(())
}

fn load_metadata(
    manifest: &Path,
    logs: &Path,
    cancel: &AtomicBool,
    timeout: Duration,
) -> Result<Metadata> {
    let directory = manifest
        .parent()
        .context("Cargo manifest has no parent directory")?;
    let mut cargo = cargo_tool_command("cargo");
    cargo
        .current_dir(directory)
        .env("RUSTUP_AUTO_INSTALL", "0")
        .args([
            "metadata",
            "--format-version",
            "1",
            "--no-deps",
            "--offline",
            "--locked",
            "--manifest-path",
        ])
        .arg(manifest);
    let output = run_process_with_timeout(
        &mut cargo,
        ProcessLogs::new(logs, "cargo-metadata"),
        cancel,
        timeout,
    )?;
    let metadata: Metadata = serde_json::from_reader(fs::File::open(output)?)?;
    ensure!(
        metadata.workspace_root.is_absolute(),
        "Cargo workspace root must be absolute"
    );
    Ok(metadata)
}

#[derive(Deserialize)]
struct Metadata {
    workspace_root: PathBuf,
    workspace_members: BTreeSet<String>,
    packages: Vec<Package>,
}

#[derive(Deserialize)]
struct Package {
    id: String,
    manifest_path: PathBuf,
}

impl Metadata {
    fn apply_membership(
        self,
        candidates: &BTreeSet<PathBuf>,
        defaults: &mut BTreeSet<BuildIdentity>,
        inspected: &mut BTreeSet<PathBuf>,
    ) {
        let workspace = self.workspace_root.join("Cargo.toml");
        let root_discovered = candidates.contains(&workspace);
        for package in self.packages {
            if !self.workspace_members.contains(&package.id) {
                continue;
            }
            let path = package.manifest_path;
            inspected.insert(path.clone());
            if root_discovered && path != workspace {
                defaults.remove(&BuildIdentity {
                    path,
                    kind: "cargo".into(),
                });
            }
        }
        inspected.insert(workspace);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cargo_membership_suppresses_only_members_of_a_discovered_workspace() {
        let workspace = PathBuf::from("/repo/Cargo.toml");
        let member = PathBuf::from("/repo/member/Cargo.toml");
        let independent = PathBuf::from("/repo/independent/Cargo.toml");
        let member_identity = BuildIdentity {
            path: member.clone(),
            kind: "cargo".into(),
        };
        let independent_identity = BuildIdentity {
            path: independent.clone(),
            kind: "cargo".into(),
        };
        let metadata = || Metadata {
            workspace_root: "/repo".into(),
            workspace_members: BTreeSet::from(["member".into()]),
            packages: vec![
                Package {
                    id: "member".into(),
                    manifest_path: member.clone(),
                },
                Package {
                    id: "independent".into(),
                    manifest_path: independent.clone(),
                },
            ],
        };

        let mut defaults = BTreeSet::from([member_identity.clone(), independent_identity.clone()]);
        metadata().apply_membership(
            &BTreeSet::from([member.clone(), independent.clone()]),
            &mut defaults,
            &mut BTreeSet::new(),
        );
        assert!(defaults.contains(&member_identity));

        let mut inspected = BTreeSet::new();
        metadata().apply_membership(
            &BTreeSet::from([workspace.clone(), member.clone(), independent.clone()]),
            &mut defaults,
            &mut inspected,
        );
        assert_eq!(defaults, BTreeSet::from([independent_identity]));
        assert_eq!(inspected, BTreeSet::from([workspace, member]));
    }
}
