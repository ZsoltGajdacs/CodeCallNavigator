//! Detect an incompatible configured CLI before sending desktop query requests.
mod flow_comparison;
mod flow_expansion;
use super::query_process::{active, stop_child};
use crate::runtime::Runtime;
use anyhow::{Context, Result, ensure};
use codecallnavigator::architecture::style::Style;
use std::{
    io::Read,
    os::unix::process::CommandExt,
    process::{Child, Command, Stdio},
    sync::{atomic::AtomicBool, mpsc},
    time::{Duration, Instant},
};

#[derive(Clone)]
pub(super) struct Capabilities {
    pub flow_languages: Vec<String>,
    pub flow_comparison: bool,
    pub comparison_changes: bool,
    pub git_comparison_changes: bool,
    pub class_flow_comparison: Option<u32>,
    pub class_comparison_source: Option<u32>,
    pub local_snapshots: Option<LocalSnapshots>,
    pub flow_expansion: bool,
    pub architecture_boundaries: ArchitectureSupport,
    pub observation: bool,
    pub automatic_refresh: bool,
    pub analysis_failure_version: u32,
}

#[derive(Clone, Debug)]
pub(crate) enum ArchitectureSupport {
    Unavailable,
    Styles(Vec<Style>),
}

impl ArchitectureSupport {
    const LEGACY_STYLES: [Style; 6] = [
        Style::Hexagonal,
        Style::CleanOnion,
        Style::Layered,
        Style::VerticalSlice,
        Style::BoundedContext,
        Style::ModularMonolith,
    ];

    pub(crate) fn legacy_supports(style: Style) -> bool {
        Self::LEGACY_STYLES.contains(&style)
    }

    pub(crate) fn supports(&self, style: Style) -> bool {
        matches!(self, Self::Styles(styles) if styles.contains(&style))
    }
}

#[derive(Clone, Copy)]
pub(super) struct LocalSnapshots {
    pub exact_targets: bool,
}

pub(super) fn check(
    runtime: &Runtime,
    cancel: &AtomicBool,
    started: Instant,
) -> Result<Capabilities> {
    let mut child = Command::new(&runtime.engine)
        .arg("capabilities")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .context("Cannot inspect CLI capabilities")?;
    let result = (|| {
        let bytes = read_output(&mut child, cancel, started)?;
        let languages = validate(&bytes)?;
        require_exit(&mut child, cancel, started)?;
        Ok(languages)
    })();
    stop_child(&mut child);
    result
}

fn read_output(child: &mut Child, cancel: &AtomicBool, started: Instant) -> Result<Vec<u8>> {
    let output = child
        .stdout
        .take()
        .context("CLI capability output is unavailable")?;
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let mut bytes = Vec::new();
        let result = output
            .take(1024 * 1024 + 1)
            .read_to_end(&mut bytes)
            .map(|_| bytes);
        let _ = sender.send(result);
    });
    loop {
        active(cancel, started)?;
        match receiver.recv_timeout(Duration::from_millis(20)) {
            Ok(result) => return Ok(result?),
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(error) => return Err(error.into()),
        }
    }
}

fn validate(bytes: &[u8]) -> Result<Capabilities> {
    ensure!(
        bytes.len() <= 1024 * 1024,
        "CLI capability response exceeds 1 MiB"
    );
    let capabilities: serde_json::Value = serde_json::from_slice(bytes)
        .context("Configured CLI does not expose compatible graph queries")?;
    ensure!(
        capabilities["query_version"] == codecallnavigator::query::VERSION,
        "Unsupported CLI query version"
    );
    let operations = capabilities["operations"]
        .as_array()
        .context("CLI omitted query capabilities")?;
    for operation in [
        "snapshot",
        "render_selection",
        "inspect",
        "architecture",
        "live_source",
        "explorer",
        "flow",
        "flow_resources",
        "search",
        "status",
    ] {
        ensure!(
            operations.iter().any(|name| name == operation),
            "Configured CLI lacks required desktop operation {operation}"
        );
    }
    let flow_languages = serde_json::from_value(capabilities["flow_languages"].clone())
        .context("CLI omitted supported flow languages")?;
    let observation = supports_observation(&capabilities, operations);
    let automatic_refresh = observation && supports_automatic(&capabilities);
    Ok(Capabilities {
        flow_languages,
        flow_comparison: flow_comparison::supported(&capabilities, operations),
        comparison_changes: capabilities["comparison_changes"]["version"] == 1
            && operations.iter().any(|name| name == "comparison_changes"),
        git_comparison_changes: capabilities["git_comparison_changes"]["version"] == 1
            && operations
                .iter()
                .any(|name| name == "git_comparison_changes"),
        class_flow_comparison: bound_detail_depth(
            &capabilities,
            operations,
            "class_flow_comparison",
        ),
        class_comparison_source: bound_detail_depth(
            &capabilities,
            operations,
            "class_comparison_source",
        ),
        local_snapshots: local_snapshots(&capabilities, operations),
        flow_expansion: flow_expansion::supported(&capabilities, operations),
        architecture_boundaries: architecture_support(&capabilities, operations),
        observation,
        automatic_refresh,
        analysis_failure_version: if capabilities["analysis_failure_version"]
            == codecallnavigator::protocol::FAILURE_VERSION
        {
            codecallnavigator::protocol::FAILURE_VERSION
        } else {
            1
        },
    })
}

fn architecture_support(
    capabilities: &serde_json::Value,
    operations: &[serde_json::Value],
) -> ArchitectureSupport {
    let detail = &capabilities["architecture_boundaries"];
    if !operations
        .iter()
        .any(|name| name == "architecture_boundaries")
        || detail["version"] != 1
    {
        return ArchitectureSupport::Unavailable;
    }
    let styles = detail["styles"].as_array().map_or_else(
        || ArchitectureSupport::LEGACY_STYLES.to_vec(),
        |styles| {
            styles
                .iter()
                .filter_map(|style| serde_json::from_value(style.clone()).ok())
                .collect()
        },
    );
    ArchitectureSupport::Styles(styles)
}

fn bound_detail_depth(
    capabilities: &serde_json::Value,
    operations: &[serde_json::Value],
    name: &str,
) -> Option<u32> {
    let detail = &capabilities[name];
    supports_snapshot_bound(detail, operations, name).then(|| {
        let maximum = u64::from(codecallnavigator::query::MAX_CLASS_COMPARISON_DEPTH);
        detail["maximum_depth"]
            .as_u64()
            .unwrap_or(1)
            .clamp(1, maximum) as u32
    })
}

fn supports_snapshot_bound(
    detail: &serde_json::Value,
    operations: &[serde_json::Value],
    name: &str,
) -> bool {
    operations.iter().any(|operation| operation == name)
        && detail["version"] == 1
        && detail["snapshot_binding"] == true
}

fn local_snapshots(
    capabilities: &serde_json::Value,
    operations: &[serde_json::Value],
) -> Option<LocalSnapshots> {
    let snapshots = &capabilities["local_snapshots"];
    let commands = (
        snapshots["status_query"].as_str(),
        snapshots["prepare_command"].as_str(),
        snapshots["cancel_command"].as_str(),
    );
    let supported = operations.iter().any(|name| name == "snapshot_status")
        && snapshots["version"] == 1
        && commands
            == (
                Some("snapshot_status"),
                Some("prepare_snapshot"),
                Some("cancel"),
            );
    supported.then_some(LocalSnapshots {
        exact_targets: snapshots["exact_targets"] == true,
    })
}

fn supports_observation(
    capabilities: &serde_json::Value,
    operations: &[serde_json::Value],
) -> bool {
    let freshness = &capabilities["freshness"];
    operations.iter().any(|name| name == "freshness")
        && freshness["version"] == codecallnavigator::freshness::VERSION
        && freshness["streaming"] == true
        && freshness["mode"] == "verified_polling"
        && freshness["limited"] == true
        && freshness["reconcile_milliseconds"]
            == codecallnavigator::freshness::RECONCILE_MILLISECONDS
        && freshness["heartbeat_milliseconds"]
            == codecallnavigator::freshness::HEARTBEAT_MILLISECONDS
}

fn supports_automatic(capabilities: &serde_json::Value) -> bool {
    let automatic = &capabilities["automatic_refresh"];
    let session = &capabilities["analysis_session"];
    supports_session(session)
        && automatic["initial_session_version"]
            == codecallnavigator::refresh::OBSERVE_SESSION_VERSION
        && automatic["version"] == 1
        && automatic["activity_version"] == 1
        && automatic["observe_flag"] == "--auto-refresh"
        && automatic["debounce_milliseconds"] == 300
        && automatic["cancel_command"] == "cancel_refresh"
}

fn supports_session(session: &serde_json::Value) -> bool {
    use codecallnavigator::refresh::{SESSION_VERSION, VERSION};
    let versions = (
        session["version"].as_u64(),
        session["activity_version"].as_u64(),
    );
    let commands = (
        session["command"].as_str(),
        session["cancel_command"].as_str(),
    );
    versions == (Some(u64::from(SESSION_VERSION)), Some(u64::from(VERSION)))
        && commands == (Some("analysis-session"), Some("cancel_refresh"))
}

fn require_exit(child: &mut Child, cancel: &AtomicBool, started: Instant) -> Result<()> {
    let completed = Instant::now();
    loop {
        active(cancel, started)?;
        if let Some(status) = child.try_wait()? {
            ensure!(status.success(), "CLI capability command failed ({status})");
            return Ok(());
        }
        ensure!(
            completed.elapsed() < Duration::from_secs(5),
            "CLI capability command did not exit promptly"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn automatic_refresh_requires_its_complete_optional_contract() {
        let mut value = codecallnavigator::query::capabilities();
        value["automatic_refresh"] = serde_json::json!({
            "version":1,"activity_version":1,"observe_flag":"--auto-refresh",
            "initial_session_version":1,"debounce_milliseconds":300,"cancel_command":"cancel_refresh"
        });
        assert!(
            validate(&serde_json::to_vec(&value).unwrap())
                .unwrap()
                .automatic_refresh
        );
        let mut stale = value.clone();
        stale["automatic_refresh"]
            .as_object_mut()
            .unwrap()
            .remove("initial_session_version");
        assert!(
            !validate(&serde_json::to_vec(&stale).unwrap())
                .unwrap()
                .automatic_refresh
        );
        value["automatic_refresh"]["activity_version"] = 2.into();
        assert!(
            !validate(&serde_json::to_vec(&value).unwrap())
                .unwrap()
                .automatic_refresh
        );
        value.as_object_mut().unwrap().remove("automatic_refresh");
        assert!(
            !validate(&serde_json::to_vec(&value).unwrap())
                .unwrap()
                .automatic_refresh
        );
    }

    #[test]
    fn optional_observation_support_does_not_disable_legacy_graph_queries() {
        let mut capabilities = codecallnavigator::query::capabilities();
        assert!(
            validate(&serde_json::to_vec(&capabilities).unwrap())
                .unwrap()
                .observation
        );
        capabilities.as_object_mut().unwrap().remove("freshness");
        capabilities
            .as_object_mut()
            .unwrap()
            .remove("analysis_failure_version");
        let legacy = validate(&serde_json::to_vec(&capabilities).unwrap()).unwrap();
        assert!(!legacy.observation);
        assert_eq!(legacy.analysis_failure_version, 1);
        assert!(
            legacy
                .flow_languages
                .iter()
                .any(|language| language == "typescript")
        );
    }

    #[test]
    fn exact_snapshot_targets_are_optional_for_snapshot_lookup() {
        let mut wire = codecallnavigator::query::capabilities();
        let current = validate(&serde_json::to_vec(&wire).unwrap()).unwrap();
        assert!(current.local_snapshots.unwrap().exact_targets);

        wire["local_snapshots"]
            .as_object_mut()
            .unwrap()
            .remove("exact_targets");
        let older = validate(&serde_json::to_vec(&wire).unwrap()).unwrap();
        assert!(!older.local_snapshots.unwrap().exact_targets);
    }
}

#[cfg(test)]
mod flow_expansion_tests;
