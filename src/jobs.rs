mod analysis;
mod queries;
pub(crate) use crate::workspace::{Boot, data_directory, load_boot};
use crate::{app::State, projection};
pub(crate) use analysis::Purpose as AnalysisPurpose;
use analysis::poll_analysis;
pub use queries::NeighborOutput;
use queries::poll_graph;
pub(crate) use queries::{finish_initial_metrics, layout_graph};
use rune::{Latest, Tx, Waker};
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
        mpsc,
    },
    time::Duration,
};

type Fallible<T> = Result<T, String>;

pub struct Jobs {
    pub boot: Latest<Fallible<Boot>>,
    pub source: Latest<crate::source_popup::SourceOutput>,
    pub discovery: Latest<crate::build_discovery::Output>,
    pub analysis: Latest<analysis::Output>,
    pub cache_clear: Latest<crate::cache_jobs::Output>,
    pub layout: Latest<(u64, u64, Fallible<projection::GraphView>)>,
    pub search: Latest<crate::search::SearchOutput>,
    pub search_activation: Latest<crate::search::ActivationOutput>,
    pub neighbors: Latest<NeighborOutput>,
    pub file_focus: Latest<crate::graph_interaction::FileFocusOutput>,
    pub file_focus_cancel: Arc<std::sync::atomic::AtomicBool>,
    pub persistence: Latest<Fallible<()>>,
    pub progress_sender: mpsc::Sender<(u64, String)>,
    pub progress_receiver: mpsc::Receiver<(u64, String)>,
    pub waker: Option<Waker>,
    pub layout_cancel: Arc<std::sync::atomic::AtomicBool>,
    pub neighbors_cancel: Arc<std::sync::atomic::AtomicBool>,
    save_revision: Arc<AtomicU64>,
    pub(crate) save_lock: Arc<Mutex<()>>,
}

impl Default for Jobs {
    fn default() -> Self {
        let (progress_sender, progress_receiver) = mpsc::channel();
        Self {
            boot: Latest::default(),
            source: Latest::default(),
            discovery: Latest::default(),
            analysis: Latest::default(),
            cache_clear: Latest::default(),
            layout: Latest::default().debounce(Duration::from_millis(50)),
            search: Latest::default().debounce(Duration::from_millis(100)),
            search_activation: Latest::default(),
            neighbors: Latest::default(),
            file_focus: Latest::default(),
            file_focus_cancel: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            persistence: Latest::default().debounce(Duration::from_millis(300)),
            progress_sender,
            progress_receiver,
            waker: None,
            layout_cancel: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            neighbors_cancel: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            save_revision: Arc::new(AtomicU64::new(0)),
            save_lock: Arc::new(Mutex::new(())),
        }
    }
}

pub fn setup(state: &mut State, waker: Waker) {
    state
        .graph_interaction
        .boundary_trace
        .set_waker(waker.clone());
    state.jobs.boot.set_waker(waker.clone());
    state.jobs.source.set_waker(waker.clone());
    state.flow_workspace.job.set_waker(waker.clone());
    state.flow_workspace.set_expansion_waker(waker.clone());
    state.flow_residency.set_waker(waker.clone());
    state.flow_comparison.set_waker(waker.clone());
    state.jobs.discovery.set_waker(waker.clone());
    state.project_open.set_waker(waker.clone());
    state.jobs.analysis.set_waker(waker.clone());
    state.reload.job.set_waker(waker.clone());
    state.jobs.cache_clear.set_waker(waker.clone());
    state.jobs.layout.set_waker(waker.clone());
    state.connection_listing.set_waker(waker.clone());
    state.jobs.search.set_waker(waker.clone());
    state.jobs.search_activation.set_waker(waker.clone());
    state.jobs.neighbors.set_waker(waker.clone());
    state.jobs.file_focus.set_waker(waker.clone());
    state.jobs.persistence.set_waker(waker.clone());
    state.jobs.waker = Some(waker);
    if state.uses_fixture_queries() {
        return;
    }
    state.status = "Opening saved workspace…".into();
    state.jobs.boot.request(data_directory(), |directory| {
        load_boot(directory).map_err(|error| error.to_string())
    });
}

impl State {
    pub fn choose_folder(&mut self, tx: &mut Tx) {
        if self.project_job_busy() {
            return;
        }
        let options = rune::FileDialogOptions {
            title: "Choose a project folder".into(),
            ..Default::default()
        };
        tx.open_folder(options, |state: &mut State, answer, _| match answer {
            Ok(Some(path)) => {
                state.open_project(path.to_string_lossy().into_owned());
            }
            Ok(None) => {}
            Err(error) => state.warning = format!("Could not open the folder chooser: {error}"),
        });
    }

    pub fn save_session(&mut self) {
        self.dirty_session = false;
        if self.scene {
            return;
        }
        let Some(store) = self.store.clone() else {
            return;
        };
        let Ok(session) = serde_json::to_value(self.session()) else {
            return;
        };
        let latest = self.jobs.save_revision.clone();
        let revision = latest.fetch_add(1, Ordering::AcqRel) + 1;
        let lock = self.jobs.save_lock.clone();
        self.jobs.persistence.request(session, move |session| {
            let _guard = lock
                .lock()
                .map_err(|_| "Session writer failed".to_string())?;
            if latest.load(Ordering::Acquire) != revision {
                return Ok(());
            }
            crate::workspace::save_session(&store, session).map_err(|error| error.to_string())
        });
    }
}

pub fn poll(state: &mut State, time: f64, tx: &mut Tx) -> bool {
    let mut changed = crate::source_popup::poll(state, time, tx)
        | crate::graph_interaction::poll(state, time, tx)
        | poll_progress(state)
        | poll_boot(state)
        | crate::build_discovery::poll(state)
        | crate::project_open::poll(state)
        | poll_analysis(state)
        | crate::generation_reload::poll(state)
        | crate::cache_jobs::poll(state)
        | crate::cache_retention::poll(state)
        | poll_graph(state)
        | crate::boundary_trace::poll(state)
        | crate::connection_listing::poll(state, tx)
        | poll_persistence(state)
        | crate::freshness_workspace::poll(state)
        | crate::view::poll_stage_clock(state, tx)
        | crate::flow_workspace::poll(state, tx)
        | state.poll_comparison()
        | state.flow_comparison.restore_scroll(tx);
    let preview_focus = tx.focused().filter(|_| tx.focus_visible());
    changed |= state.flow_comparison.sync_change_focus(preview_focus);
    changed |= state.flow_comparison.poll_hover_preview(time, tx);
    changed |= crate::flow_residency::poll(state, time, tx);
    changed |= crate::graph_motion::poll(state, time, tx);
    changed |= crate::view::within_class::dismiss_missing(state);
    changed |= crate::explorer::poll(state, time, tx);
    changed |= state.constrain_panes(state.ui.window_width);
    if state.needs_layout {
        state.request_layout();
        changed = true;
    }
    if state.dirty_session {
        state.save_session();
    }
    if ready_to_quit(state) {
        tx.quit();
    }
    changed
}

fn poll_progress(state: &mut State) -> bool {
    let mut changed = false;
    for (epoch, message) in state.jobs.progress_receiver.try_iter() {
        if epoch != state.epoch {
            continue;
        }
        state.status = message;
        changed = true;
    }
    changed
}

fn poll_persistence(state: &mut State) -> bool {
    let Some(result) = state.jobs.persistence.take() else {
        return false;
    };
    if let Err(error) = result {
        state.warning = format!("Could not save navigation state: {error}");
    }
    true
}

fn ready_to_quit(state: &State) -> bool {
    state.closing && foreground_finished(state) && background_stopped(state)
}
fn foreground_finished(state: &State) -> bool {
    !state.jobs.analysis.is_pending()
        && !state.jobs.cache_clear.is_pending()
        && !state.project_open.worker_pending()
        && !state.reload.job.is_pending()
        && !state.jobs.persistence.is_pending()
}
fn background_stopped(state: &State) -> bool {
    state.freshness.stopped()
        && state.cache_retention.stopped()
        && state.flow_comparison.stopped()
        && state.flow_workspace.expansion_stopped()
        && state.flow_residency.stopped()
}

fn poll_boot(state: &mut State) -> bool {
    let Some(result) = state.jobs.boot.take() else {
        return false;
    };
    match result {
        Ok(boot) => restore_workspace(state, boot),
        Err(error) => {
            state.warning = error;
            state.status = "Could not open the saved workspace".into();
        }
    }
    true
}

fn restore_workspace(state: &mut State, mut boot: Boot) {
    state.store = Some(boot.store);
    state.runtime = Some(boot.runtime);
    if state.closing {
        return;
    }
    if let Some(session) = &mut boot.session {
        restore_project_history(state, session, boot.active_folder.as_deref());
    }
    if state.project_open.folder.is_some() {
        state.open_saved_project_graph();
        state.dirty_session = true;
        return;
    }
    if !boot.warnings.is_empty() {
        state.warning = boot.warnings.join("\n");
    }
    state.project_open.folder = boot.active_folder;
    restore_navigation(state, boot.session, boot.editable_root);
    if let Some(graph) = boot.graph {
        crate::graph_install::install(state, graph, crate::graph_install::Mode::Restore);
    } else {
        state.nav.selected = None;
        state.nav.focus = None;
        state.nav.focus_target = None;
        state.nav.path_from = None;
        state.nav.path_to = None;
        state.nav.show_path = false;
        state.status = "Choose a project folder to begin".into();
    }
    state.discover_root();
}

fn restore_project_history(
    state: &mut State,
    session: &mut crate::app::SavedSession,
    folder: Option<&str>,
) {
    let mut projects = std::mem::take(&mut session.recent_projects);
    for recent in state.recent_projects.iter().rev() {
        crate::recent_projects::remember(&mut projects, recent);
    }
    state.recent_projects = crate::recent_projects::restore(
        projects,
        state
            .project_open
            .folder
            .as_deref()
            .or(folder)
            .unwrap_or_default(),
    );
    state.project_open.linked_roots = std::mem::take(&mut session.linked_roots);
    if let (Some(folder), Some(descriptor)) = (folder, &session.graph_context)
        && !descriptor.roots.is_empty()
    {
        state.project_open.linked_roots.insert(
            crate::source_path::identity(folder),
            descriptor.roots.clone(),
        );
    }
}

fn restore_navigation(
    state: &mut State,
    session: Option<crate::app::SavedSession>,
    editable_root: Option<String>,
) {
    if state.root_was_edited {
        return;
    }
    if let Some(root) = editable_root {
        state.root = rune::TextEdit::new(root);
    }
    if let Some(session) = session {
        let active = state.project_open.folder.as_deref().unwrap_or_default();
        if session.active_folder.is_some()
            || crate::source_path::identity(&session.root) == crate::source_path::identity(active)
        {
            state.saved_builds = session.selected_builds;
            state.saved_targets = session.selected_targets;
            state.cargo_options = session.cargo_options;
        }
        state.nav = session.navigation;
        state.ui.restore(session.presentation);
        state.auto_fit = state.in_connection_canvas() && state.nav.overview_camera().is_none();
    }
}

pub fn close(state: &mut State, _: &mut Tx) {
    state.closing = true;
    state.reset_boundary_trace();
    state.project_open.stop();
    state.cancel.store(true, Ordering::Release);
    state.cancel_graph_layout();
    state.jobs.neighbors_cancel.store(true, Ordering::Release);
    state.freshness.stop();
    state.cache_retention.stop();
    state.reload.stop();
    state.jobs.file_focus_cancel.store(true, Ordering::Release);
    state.close_source();
    state.close_search();
    state.close_flow();
    state.flow_comparison.close();
    state.flow_residency.retire(state.query_context.clone());
    state.save_session();
}

#[cfg(test)]
#[path = "jobs/adoption_tests.rs"]
mod adoption_tests;
#[cfg(test)]
#[path = "jobs/comparison_tests.rs"]
mod comparison_tests;
