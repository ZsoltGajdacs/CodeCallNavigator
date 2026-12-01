//! Terminal worker outcomes cannot restart a completed writer or strand native shutdown.
use super::*;
fn driver() -> (Driver, tempfile::TempDir, tempfile::TempDir, Runtime<State>) {
    let project = tempfile::tempdir().unwrap();
    let output = tempfile::tempdir().unwrap();
    let value = super::super::config::tests::value(project.path());
    let config = Configuration::decode(&serde_json::to_vec(&value).unwrap()).unwrap();
    let worker = Worker::start(output.path().into(), Duration::from_secs(1)).unwrap();
    let driver = Driver::new(config, worker, Instant::now());
    let runtime = Runtime::new(
        State::fixture(),
        |_, _| rune::el(),
        (1050.0, 680.0),
        rune::Env::new(true, 1.0),
    );
    (driver, project, output, runtime)
}
fn next_reply(driver: &Driver, deadline: Instant) -> Reply {
    loop {
        if let Some(reply) = driver.io.reply() {
            return reply;
        }
        assert!(Instant::now() < deadline);
        std::thread::yield_now();
    }
}

#[test]
fn no_graph_toolbar_entry_opens_comparison_controls() {
    let (mut driver, _project, _output, _) = driver();
    let mut runtime = Runtime::new(
        State::new(),
        crate::view::view,
        (1050.0, 680.0),
        rune::Env::new(true, 1.0),
    );
    runtime.frame(0.0);
    assert!(runtime.find("compare-flows").is_some());
    driver.phase = Phase::Editing(Editor::Entry);
    let deadline = Instant::now() + Duration::from_secs(2);
    while !runtime.state.flow_comparison.controls.visible {
        assert!(
            Instant::now() < deadline,
            "Actual toolbar entry did not open comparison"
        );
        driver.advance(&mut runtime);
        runtime.frame(1.0 / 60.0);
        std::thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(driver.phase, Phase::Editing(Editor::Base));
    assert!(runtime.find("comparison-base").is_some());
    assert!(runtime.find("comparison-head").is_some());
    assert!(runtime.state.graph.is_none());
}

#[test]
fn cancellation_arms_only_after_comparison_work_drains() {
    let (mut driver, project, _output, mut runtime) = driver();
    runtime.state.project_open.folder = Some(project.path().to_string_lossy().into_owned());
    runtime.state.show_flow_comparison();
    let arm = Phase::Cancellation(Cancellation::Arm);
    driver.phase = arm;

    assert!(runtime.state.flow_comparison.pending());
    driver.advance(&mut runtime);
    driver.observed(&runtime);
    assert_eq!(driver.phase, arm);
    assert_eq!(driver.external_sequence, 0);

    let deadline = Instant::now() + Duration::from_secs(2);
    while !runtime.state.flow_comparison.stopped() {
        assert!(
            Instant::now() < deadline,
            "Comparison history work did not drain"
        );
        runtime.state.flow_comparison.poll();
        std::thread::yield_now();
    }
    assert!(!runtime.state.flow_comparison.pending());
    driver.observed(&runtime);
    assert_eq!(driver.phase, Phase::ExternalWait);
    assert_eq!(driver.external_sequence, 1);
}

#[test]
fn terminal_write_failure_is_terminal_instead_of_retrying_a_finished_worker() {
    let (mut driver, _project, output, mut runtime) = driver();
    std::fs::create_dir(output.path().join("report.json")).unwrap();
    driver.finish(true).unwrap();
    let deadline = Instant::now() + Duration::from_secs(2);
    let reply = next_reply(&driver, deadline);
    assert!(
        driver.reply(&mut runtime, reply).is_ok(),
        "Report-write failure must close normally, not restart finish"
    );
    assert_eq!(driver.phase, Phase::Closing);
    assert!(runtime.state.closing);
}
#[test]
fn cancelled_external_reply_cannot_queue_another_terminal_report() {
    let (mut driver, _project, output, mut runtime) = driver();
    driver
        .external(Operation::ArmGitGate, Checkpoint::GateArmed, Phase::Boot)
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(2);
    while !output.path().join("external-01-request.json").exists() {
        assert!(Instant::now() < deadline);
        std::thread::yield_now();
    }
    driver.fail(&mut runtime, "controlled cancellation".into());
    let reply = next_reply(&driver, deadline);
    assert!(
        driver.reply(&mut runtime, reply).is_ok(),
        "Obsolete cancelled exchange must not finish again"
    );
    assert_eq!(driver.phase, Phase::Writing);
    let terminal = next_reply(&driver, deadline);
    driver.reply(&mut runtime, terminal).unwrap();
    assert_eq!(driver.phase, Phase::Closing);
}
