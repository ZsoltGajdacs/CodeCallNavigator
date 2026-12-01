//! Transient search lifecycle; matching belongs to core and navigation to graph interaction.
use crate::{
    app::{RESULT_PAGE_SIZE, State},
    search_shortcut::DoubleShift,
};
use codecallnavigator::{
    graph::{Filter, GraphIndex},
    query::{EntryPointSearch, EntryPointSearchHit, EntryPointSelection},
    search::{NameSearchQuery, SearchCategory, SearchHit, SearchPage, SearchTarget},
};
use rune::{Key, KeyEvent, TextEdit, Tx};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tab {
    Symbols(SearchCategory),
    EntryPoints,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Request {
    serial: u64,
    epoch: u64,
    generation: Option<String>,
    query: String,
    tab: Tab,
    entry_filter: Option<Filter>,
    page: usize,
}

pub enum Results {
    Idle,
    Loading,
    Ready(SearchPage),
    Entries(EntryPointSearch),
    Failed(String),
}

pub struct Workspace {
    pub open: bool,
    pub input: TextEdit,
    pub tab: Tab,
    pub page: usize,
    pub selected: usize,
    pub results: Results,
    pub shortcut: DoubleShift,
    source: Option<Arc<GraphIndex>>,
    cancelled: Arc<AtomicBool>,
    activation_cancelled: Arc<AtomicBool>,
    serial: u64,
    requested: Option<Request>,
}
impl Default for Workspace {
    fn default() -> Self {
        Self {
            open: false,
            input: TextEdit::new(""),
            tab: Tab::Symbols(SearchCategory::All),
            page: 0,
            selected: 0,
            results: Results::Idle,
            shortcut: DoubleShift::default(),
            source: None,
            cancelled: Arc::new(AtomicBool::new(false)),
            activation_cancelled: Arc::new(AtomicBool::new(false)),
            serial: 0,
            requested: None,
        }
    }
}
impl Workspace {
    pub fn hits(&self) -> &[SearchHit] {
        match &self.results {
            Results::Ready(page) => &page.hits,
            _ => &[],
        }
    }
    pub(crate) fn entries(&self) -> &[EntryPointSearchHit] {
        match &self.results {
            Results::Entries(page) => &page.hits,
            _ => &[],
        }
    }
    fn hit_count(&self) -> usize {
        self.hits().len() + self.entries().len()
    }
    pub fn more(&self) -> bool {
        match &self.results {
            Results::Ready(page) => page.more,
            Results::Entries(page) => page.more,
            _ => false,
        }
    }
    fn request(&self, state: &State) -> Request {
        Request {
            serial: self.serial,
            epoch: state.epoch,
            generation: state.generation.clone(),
            query: self.input.text.clone(),
            tab: self.tab,
            entry_filter: (self.tab == Tab::EntryPoints).then(|| state.nav.filter.clone()),
            page: self.page,
        }
    }
}

pub struct ActivationOutput {
    epoch: u64,
    revision: u64,
    result: Result<SearchTarget, String>,
}
pub struct SearchOutput {
    request: Request,
    result: Result<Results, String>,
}

impl State {
    pub fn search_window_height(&self) -> f32 {
        if self.flow_workspace.current.is_some() {
            self.flow_workspace.window[1]
        } else {
            self.source_popup.interaction.window[1]
        }
    }
    pub fn open_search(&mut self) {
        self.cancel_search_activation();
        if !matches!(self.search.results, Results::Ready(_) | Results::Entries(_)) {
            self.search.cancelled.store(true, Ordering::Release);
            self.jobs.search.cancel();
            self.search.requested = None;
        }
        self.cancel_graph_press();
        self.close_source();
        self.ui.overlay = None;
        self.search.open = true;
        self.search.input.focused = true;
        self.search
            .input
            .set_selection(0, self.search.input.text.len());
        self.search.shortcut.reset();
    }
    pub fn close_search(&mut self) {
        self.search.cancelled.store(true, Ordering::Release);
        self.cancel_search_activation();
        self.search.open = false;
        self.search.input.focused = false;
        self.search.shortcut.reset();
    }

    fn cancel_search_activation(&mut self) {
        self.search
            .activation_cancelled
            .store(true, Ordering::Release);
        self.jobs.search_activation.cancel();
    }
    pub(crate) fn set_search_tab(&mut self, tab: Tab) {
        if self.search.tab != tab {
            self.search.tab = tab;
            self.request_search();
        }
        self.search.input.focused = true;
    }
    pub fn request_search(&mut self) {
        self.search.cancelled.store(true, Ordering::Release);
        self.search.page = 0;
        self.search.selected = 0;
        self.search.requested = None;
        self.search.results = Results::Loading;
        self.jobs.search.cancel();
    }
    pub fn step_search(&mut self, forward: bool) {
        if forward && !self.search.more() {
            return;
        }
        self.search.page = if forward {
            self.search.page + 1
        } else {
            self.search.page.saturating_sub(1)
        };
        self.search.selected = 0;
        self.search.requested = None;
        self.search.results = Results::Loading;
        self.jobs.search.cancel();
    }
    pub fn activate_search(&mut self, index: usize) {
        if !same_graph(self.search.source.as_ref(), self.graph.as_ref())
            || self.search.requested.as_ref() != Some(&self.search.request(self))
        {
            return;
        }
        if let Some(hit) = self.search.entries().get(index).cloned() {
            self.close_search();
            self.close_flow();
            let symbol = hit.entry.symbol;
            self.focus_entry_point_with_witness(
                symbol.clone(),
                hit.witness.map_or_else(Vec::new, |path| path.symbols),
            );
            if self.nav.connection_mode() == Some(crate::navigation::ConnectionMode::Listing) {
                self.reveal_listing_entry_on_return(&symbol);
            }
            return;
        }
        let Some(hit) = self.search.hits().get(index).cloned() else {
            return;
        };
        self.close_search();
        self.close_flow();
        self.activate_search_target(hit.target);
    }

    fn activate_search_target(&mut self, target: SearchTarget) {
        if self.uses_fixture_queries() || matches!(target, SearchTarget::Method { .. }) {
            self.reveal_search_target(target);
            return;
        }
        let queries = match self.graph_queries() {
            Ok(queries) => queries,
            Err(error) => {
                self.warning = error;
                return;
            }
        };
        let epoch = self.epoch;
        let revision = self.revision;
        self.search.activation_cancelled = Arc::new(AtomicBool::new(false));
        let cancel = self.search.activation_cancelled.clone();
        self.jobs.search_activation.request(target, move |target| {
            let result = match target {
                SearchTarget::Class {
                    identity,
                    file_container,
                    ..
                } => queries
                    .class_members(&identity, &cancel)
                    .map(|members| SearchTarget::Class {
                        identity,
                        members,
                        file_container,
                    })
                    .map_err(|error| format!("{error:#}")),
                target => Ok(target),
            };
            ActivationOutput {
                epoch,
                revision,
                result,
            }
        });
    }
}

fn same_graph(a: Option<&Arc<GraphIndex>>, b: Option<&Arc<GraphIndex>>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => Arc::ptr_eq(a, b),
        (None, None) => true,
        _ => false,
    }
}

fn sync_graph(state: &mut State) -> bool {
    if same_graph(state.search.source.as_ref(), state.graph.as_ref()) {
        return false;
    }
    state.jobs.search.cancel();
    state.jobs.search_activation.cancel();
    state.search.cancelled.store(true, Ordering::Release);
    state
        .search
        .activation_cancelled
        .store(true, Ordering::Release);
    state.search.serial += 1;
    state.search.source = state.graph.clone();
    state.search.requested = None;
    state.search.results = Results::Idle;
    state.search.page = 0;
    state.search.selected = 0;

    true
}

fn submit(state: &mut State) -> bool {
    let request = state.search.request(state);
    if state.search.requested.as_ref() == Some(&request) {
        return false;
    }
    if state.search.requested.as_ref().is_some_and(|old| {
        old.query != request.query
            || old.tab != request.tab
            || old.entry_filter != request.entry_filter
    }) {
        state.search.page = 0;
        state.search.selected = 0;
    }
    let request = state.search.request(state);
    state.jobs.search.cancel();
    if request.query.trim().is_empty() {
        state.search.results = Results::Idle;
        state.search.requested = Some(request);
        return true;
    }
    if state.graph.is_none() {
        state.search.results = Results::Idle;
        state.search.requested = Some(request);
        return true;
    }
    let queries = match state.graph_queries() {
        Ok(queries) => queries,
        Err(error) => {
            state.search.results = Results::Failed(error);
            state.search.requested = Some(request);
            return true;
        }
    };
    state.search.requested = Some(request.clone());
    state.search.results = Results::Loading;
    state.search.cancelled.store(true, Ordering::Release);
    state.search.cancelled = Arc::new(AtomicBool::new(false));
    let cancel = state.search.cancelled.clone();
    state
        .jobs
        .search
        .request((queries, request), move |(queries, request)| SearchOutput {
            result: run_search(&queries, &request, &cancel).map_err(|error| format!("{error:#}")),
            request,
        });
    true
}

fn run_search(
    queries: &crate::graph_queries::GraphQueries,
    request: &Request,
    cancel: &AtomicBool,
) -> anyhow::Result<Results> {
    let offset = request.page.saturating_mul(RESULT_PAGE_SIZE);
    match request.tab {
        Tab::Symbols(category) => queries
            .search(
                &NameSearchQuery {
                    text: &request.query,
                    category,
                    offset,
                    limit: RESULT_PAGE_SIZE,
                },
                cancel,
            )
            .map(Results::Ready),
        Tab::EntryPoints => queries
            .entry_request(
                EntryPointSelection::Search {
                    text: request.query.clone(),
                    offset,
                    limit: RESULT_PAGE_SIZE,
                },
                request
                    .entry_filter
                    .as_ref()
                    .expect("entry-point search carries its filter"),
                cancel,
            )
            .map(Results::Entries),
    }
}

fn poll_results(state: &mut State) -> bool {
    let Some(output) = state.jobs.search.take() else {
        return false;
    };
    if output.request != state.search.request(state) {
        return false;
    }
    state.search.selected = 0;
    state.search.results = match output.result {
        Ok(results) => results,
        Err(error) => Results::Failed(error),
    };
    true
}

fn poll_activation(state: &mut State) -> bool {
    let Some(output) = state.jobs.search_activation.take() else {
        return false;
    };
    if output.epoch != state.epoch || output.revision != state.revision {
        return false;
    }
    match output.result {
        Ok(target) => state.reveal_search_target(target),
        Err(error) => state.warning = error,
    }
    true
}

pub fn poll(state: &mut State) -> bool {
    sync_graph(state) | submit(state) | poll_results(state) | poll_activation(state)
}

pub fn key(state: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
    let double_shift = state.search.shortcut.key(event, tx.clock());
    if double_shift || event.is_command('f') {
        state.open_search();
        return true;
    }
    if !state.search.open {
        return false;
    }
    match event.key {
        Key::Escape => state.close_search(),
        Key::Enter => state.activate_search(state.search.selected),
        Key::Down => {
            state.search.selected =
                (state.search.selected + 1).min(state.search.hit_count().saturating_sub(1));
            tx.scroll_into_view(format!("search-result-{}", state.search.selected));
        }
        Key::Up => {
            state.search.selected = state.search.selected.saturating_sub(1);
            tx.scroll_into_view(format!("search-result-{}", state.search.selected));
        }
        Key::Command(_) => {
            return !event.is_command('a')
                && !event.is_command('c')
                && !event.is_command('v')
                && !event.is_command('x');
        }
        _ => return false,
    }
    true
}

/// Observe interruptions before a focused editor can consume them.
pub(crate) fn key_activity(state: &mut State, event: &KeyEvent, tx: &mut Tx) {
    if !matches!(event.key, Key::Modifier { .. }) {
        state.search.shortcut.reset();
    }
    tx.live_only();
}
pub(crate) fn pointer_activity(state: &mut State, tx: &mut Tx) {
    state.search.shortcut.reset();
    tx.live_only();
}
pub(crate) fn focus_changed(state: &mut State, _: bool, tx: &mut Tx) {
    state.search.shortcut.reset();
    tx.live_only();
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{sync::mpsc, time::Duration};

    #[test]
    fn reopening_search_discards_a_delayed_class_activation() {
        let mut state = State::fixture();
        crate::scenes::install(&mut state);
        let node = &state.graph.as_ref().unwrap().data.nodes[0];
        let target = SearchTarget::Class {
            identity: codecallnavigator::search::ClassIdentity::from_node(node),
            members: Arc::from([0]),
            file_container: false,
        };
        let before = serde_json::to_value(&state.nav).unwrap();
        let epoch = state.epoch;
        let revision = state.revision;
        let (started, waiting) = mpsc::channel();
        let (release, proceed) = mpsc::channel();
        state.jobs.search_activation.request((), move |_| {
            started.send(()).unwrap();
            proceed.recv_timeout(Duration::from_secs(2)).unwrap();
            ActivationOutput {
                epoch,
                revision,
                result: Ok(target),
            }
        });
        waiting.recv_timeout(Duration::from_secs(2)).unwrap();
        state.open_search();
        release.send(()).unwrap();
        for _ in 0..100 {
            poll_activation(&mut state);
            std::thread::sleep(Duration::from_millis(1));
        }
        assert!(state.search.open);
        assert_eq!(
            serde_json::to_value(&state.nav).unwrap(),
            before,
            "Old class activation navigated behind the reopened modal"
        );
        assert!(state.search.activation_cancelled.load(Ordering::Acquire));
    }
    #[test]
    fn reopening_the_same_inflight_query_resubmits_it() {
        let mut state = State::fixture();
        crate::scenes::install(&mut state);
        state.search.source = state.graph.clone();
        state.search.input = rune::TextEdit::new("LoadOrder");
        state.search.results = Results::Loading;
        state.search.requested = Some(state.search.request(&state));
        state.close_search();
        state.open_search();
        assert!(
            submit(&mut state),
            "Reopened loading query retained its cancelled request identity"
        );
        for _ in 0..100 {
            poll_results(&mut state);
            if matches!(state.search.results, Results::Ready(_)) {
                break;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        assert!(matches!(state.search.results, Results::Ready(_)));
        assert!(!state.search.hits().is_empty());
    }
}
