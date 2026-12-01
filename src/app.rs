pub use crate::navigation::{Navigation, SavedSession};
use crate::{
    discovery::BuildTarget,
    jobs::Jobs,
    navigation::{ConnectionMode, GraphPresentation},
    projection::{FlowDirection, GraphView, Request},
    runtime::Runtime as AnalyzerRuntime,
};
use codecallnavigator::{graph::GraphIndex, store::SqliteStore};
use rune::TextEdit;
use std::{
    cell::RefCell,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

pub struct TargetChoice {
    pub target: BuildTarget,
    pub selected: bool,
}

pub struct State {
    pub recent_projects: Vec<String>,
    pub explorer: crate::explorer::Workspace,
    pub flow_workspace: crate::flow_workspace::Workspace,
    pub flow_residency: crate::flow_residency::Workspace,
    pub flow_comparison: crate::flow_comparison::Workspace,
    pub root: TextEdit,
    pub project_open: crate::project_open::Workspace,
    pub search: crate::search::Workspace,
    pub targets: Vec<TargetChoice>,
    pub build_discovery: crate::build_discovery::Workspace,
    pub saved_builds: Vec<PathBuf>,
    pub saved_targets: Option<Vec<crate::discovery::BuildIdentity>>,
    pub cargo_options: Option<crate::discovery::CargoOptions>,
    pub graph: Option<Arc<GraphIndex>>,
    pub query_context: Option<crate::engine_client::QueryContext>,
    pub presentation_cache: Option<crate::presentation_cache::PresentationCache>,
    pub browser_context: Option<crate::engine_client::QueryContext>,
    pub fixture_queries: bool,
    pub fixture_flow_inventory: Option<Arc<codecallnavigator::flow::FlowInventory>>,
    pub analysis_metrics: Option<codecallnavigator::metrics::Metrics>,
    pub(crate) analysis_feedback: crate::analysis_feedback::Results,
    pub store: Option<Arc<SqliteStore>>,
    pub runtime: Option<Arc<AnalyzerRuntime>>,
    pub nav: Navigation,
    pub ui: crate::presentation::Presentation,
    pub source_popup: crate::source_popup::Popup,
    pub back: Vec<Navigation>,
    pub forward: Vec<Navigation>,
    pub graph_view: GraphView,
    pub(crate) connection_listing: crate::connection_listing::Workspace,
    pub graph_motion: crate::graph_motion::Motion,
    pub edge_geometry: RefCell<crate::edges::GeometryCache>,
    pub graph_emphasis: RefCell<crate::graph_emphasis::Cache>,
    pub visual_selection: Option<String>,
    pub graph_interaction: crate::graph_interaction::Interaction,
    pub neighbors: (Vec<u32>, Vec<u32>),
    pub neighbor_pages: [usize; 2],
    pub relationships: Vec<u32>,
    pub relationship_classifications:
        std::collections::HashMap<u32, codecallnavigator::model::RelationshipClassification>,
    pub relationship_page: usize,
    pub selected_edge: Option<u32>,
    pub show_provenance: bool,
    pub status: String,
    pub warning: String,
    pub freshness: crate::freshness_workspace::Workspace,
    pub cache_retention: crate::cache_retention::Workspace,
    pub reload: crate::generation_reload::Workspace,
    pub analyzing: bool,
    pub clearing_cache: bool,
    pub scene: bool,
    pub deterministic: bool,
    pub closing: bool,
    pub epoch: u64,
    pub generation: Option<String>,
    pub revision: u64,
    pub needs_layout: bool,
    pub dirty_session: bool,
    pub root_was_edited: bool,
    pub viewport: [f32; 2],
    pub auto_fit: bool,
    pub preserve_adoption_camera: bool,
    pub visible_revision: Option<(u64, u64)>,
    pub cancel: Arc<AtomicBool>,
    pub jobs: Jobs,
}

impl State {
    pub fn new() -> Self {
        Self {
            explorer: crate::explorer::Workspace::default(),
            flow_workspace: crate::flow_workspace::Workspace::default(),
            flow_residency: Default::default(),
            flow_comparison: Default::default(),
            root: TextEdit::new(""),
            project_open: Default::default(),
            search: crate::search::Workspace::default(),
            targets: Vec::new(),
            build_discovery: Default::default(),
            recent_projects: Vec::new(),
            saved_builds: Vec::new(),
            saved_targets: None,
            cargo_options: None,
            graph: None,
            query_context: None,
            presentation_cache: None,
            browser_context: None,
            fixture_queries: false,
            fixture_flow_inventory: None,
            analysis_metrics: None,
            analysis_feedback: Default::default(),
            store: None,
            runtime: None,
            nav: Navigation::default(),
            ui: crate::presentation::Presentation::default(),
            source_popup: crate::source_popup::Popup::default(),
            back: Vec::new(),
            forward: Vec::new(),
            graph_view: GraphView::default(),
            connection_listing: Default::default(),
            graph_motion: Default::default(),
            edge_geometry: RefCell::default(),
            graph_emphasis: RefCell::default(),
            visual_selection: None,
            graph_interaction: Default::default(),
            neighbors: (Vec::new(), Vec::new()),
            neighbor_pages: [0, 0],
            relationships: Vec::new(),
            relationship_classifications: Default::default(),
            relationship_page: 0,
            selected_edge: None,
            show_provenance: false,
            status: "Choose a project folder to begin".into(),
            warning: String::new(),
            freshness: Default::default(),
            cache_retention: Default::default(),
            reload: Default::default(),
            analyzing: false,
            clearing_cache: false,
            scene: false,
            deterministic: false,
            closing: false,
            epoch: 0,
            generation: None,
            revision: 0,
            needs_layout: false,
            dirty_session: false,
            root_was_edited: false,
            viewport: [720.0, 620.0],
            auto_fit: true,
            preserve_adoption_camera: false,
            visible_revision: None,
            cancel: Arc::new(AtomicBool::new(false)),
            jobs: Jobs::default(),
        }
    }

    pub fn checkpoint(&mut self) {
        self.preserve_adoption_camera = false;
        self.reset_boundary_trace();
        self.remember_connection_position();
        self.record_graph_step(self.nav.clone());
    }

    fn remember_connection_position(&mut self) {
        if self.view_is_current() {
            self.nav.save_overview_camera();
            if self.in_connection_listing()
                && let Some(offset) = self.connection_listing.offset()
            {
                self.nav.set_listing_offset(Some(offset));
            }
        }
    }

    pub fn uses_fixture_queries(&self) -> bool {
        self.fixture_queries || self.scene || self.deterministic
    }

    pub fn graph_queries(&self) -> Result<crate::graph_queries::GraphQueries, String> {
        let graph = self.graph.clone().ok_or("No analyzed graph is loaded")?;
        if self.uses_fixture_queries() {
            return Ok(crate::graph_queries::GraphQueries::fixture(
                graph,
                self.fixture_flow_inventory.clone(),
            ));
        }
        let context = self
            .query_context
            .clone()
            .ok_or("The loaded graph has no CLI query context; refresh the workspace")?;
        Ok(crate::graph_queries::GraphQueries::cli(graph, context))
    }

    pub fn flow_supported(&self, language: &str) -> bool {
        if self.uses_fixture_queries() {
            return crate::fixture_queries::flow_supported(language);
        }
        self.query_context
            .as_ref()
            .is_some_and(|context| context.flow_supported(language))
    }

    #[cfg(test)]
    pub fn fixture() -> Self {
        let mut state = Self::new();
        state.fixture_queries = true;
        state
    }

    /// Install a new layout, including same-sized replacements, before rendering it.
    pub fn replace_graph_view(&mut self, view: GraphView) {
        self.dismiss_within_class();
        self.reset_boundary_trace();
        self.graph_motion.clear();
        self.graph_interaction.overview.expanded_bundle = None;
        self.graph_view = view;
        *self.edge_geometry.get_mut() = Default::default();
        *self.graph_emphasis.get_mut() = Default::default();
    }

    pub fn changed(&mut self) {
        self.reset_boundary_trace();
        self.dismiss_within_class();
        self.close_source();
        self.cancel_graph_press();
        self.revision += 1;
        self.needs_layout = true;
        self.graph_interaction.center_after_layout = self.nav.view
            == crate::navigation::ViewMode::Project
            && !self.preserve_adoption_camera
            && self.has_graph_focus()
            && !self.nav.show_path;
        self.dirty_session = true;
        self.refresh_neighbors();
    }

    pub fn selected(&self) -> Option<u32> {
        self.graph
            .as_ref()?
            .node_index(self.nav.selected.as_deref()?)
    }

    pub fn overview(&mut self) {
        if let Some(symbol) = self.nav.entry_point.clone() {
            self.remember_listing_entry(&symbol);
        }
        if let Some(gateway) = self.nav.boundary_gateway.clone() {
            self.remember_listing_boundary(&gateway);
        }
        if let Some(group) = self.nav.architecture_group.clone() {
            self.remember_listing_architecture(&group);
        }
        self.checkpoint();
        self.nav.overview();
        if self.nav.view != crate::navigation::ViewMode::Project {
            self.nav.selected = None;
            self.visual_selection = None;
        }
        self.finish_navigation();
    }

    fn finish_navigation(&mut self) {
        self.graph_interaction.center_after_layout = false;
        let saved = self.nav.overview_camera();
        self.auto_fit = saved.is_none();
        if let Some(camera) = saved {
            self.nav.camera = camera;
        }
        self.changed();
    }

    pub(crate) fn set_connection_mode(&mut self, mode: ConnectionMode) {
        if self
            .nav
            .connection_mode()
            .is_none_or(|current| current == mode)
        {
            return;
        }
        self.checkpoint();
        self.nav.set_connection_mode(mode);
        self.nav.overview();
        self.nav.selected = None;
        self.visual_selection = None;
        self.finish_navigation();
    }

    pub(crate) fn in_connection_listing(&self) -> bool {
        self.graph.is_some() && matches!(self.nav.presentation(), GraphPresentation::Listing(_))
    }

    pub(crate) fn in_connection_canvas(&self) -> bool {
        matches!(self.nav.presentation(), GraphPresentation::Overview(_))
    }

    pub(crate) fn set_view_mode(&mut self, mode: crate::navigation::ViewMode) {
        if self.nav.view == mode {
            return;
        }
        self.checkpoint();
        self.nav.view = mode;
        self.nav.overview();
        self.nav.selected = None;
        self.visual_selection = None;
        self.finish_navigation();
    }

    pub(crate) fn focus_entry_point(&mut self, symbol: String) {
        self.focus_entry_point_with_witness(symbol, Vec::new());
    }

    pub(crate) fn focus_entry_point_with_witness(&mut self, symbol: String, witness: Vec<String>) {
        self.remember_listing_entry(&symbol);
        self.checkpoint();
        self.nav.view = crate::navigation::ViewMode::EntryPoints;
        self.nav.overview();
        self.nav.entry_point = Some(symbol.clone());
        self.nav.entry_witness = witness;
        self.nav.selected = Some(symbol);
        self.visual_selection = None;
        self.finish_navigation();
    }

    pub(crate) fn focus_boundary(&mut self, gateway: codecallnavigator::search::ClassIdentity) {
        self.remember_listing_boundary(&gateway);
        self.checkpoint();
        self.nav.overview();
        self.nav.view = crate::navigation::ViewMode::Boundaries;
        self.nav.boundary_gateway = Some(gateway);
        self.nav.selected = None;
        self.visual_selection = None;
        self.finish_navigation();
    }

    pub(crate) fn focus_architecture_boundary(&mut self, group: String) {
        self.remember_listing_architecture(&group);
        self.checkpoint();
        self.nav.overview();
        self.nav.view = crate::navigation::ViewMode::Boundaries;
        self.nav.architecture_group = Some(group);
        self.nav.selected = None;
        self.visual_selection = None;
        self.finish_navigation();
    }

    pub(crate) fn set_boundary_style(
        &mut self,
        style: codecallnavigator::architecture::style::Mode,
    ) {
        self.close_overlay();
        if self.nav.boundary_style == style {
            return;
        }
        self.checkpoint();
        self.nav.boundary_style = style;
        let view = crate::navigation::ViewMode::Boundaries;
        self.nav
            .set_overview_depth(view, self.nav.overview_depth(view));
        self.nav.set_listing_offset(None);
        self.nav.overview();
        self.nav.selected = None;
        self.visual_selection = None;
        self.finish_navigation();
    }

    pub fn set_direction(&mut self, direction: FlowDirection) {
        self.checkpoint();
        self.nav.set_direction(direction);
        self.finish_navigation();
    }

    pub fn collapse_all(&mut self) {
        self.checkpoint();
        self.nav.expanded.clear();
        self.nav.overview();
        self.finish_navigation();
    }

    pub fn history(&mut self, forward: bool) {
        let destination = if forward {
            &mut self.forward
        } else {
            &mut self.back
        };
        let Some(previous) = destination.pop() else {
            return;
        };
        self.reset_boundary_trace();
        self.remember_connection_position();
        // History explicitly owns its saved camera, even if it equals this frame.
        self.graph_motion.interrupt_camera();
        let old = std::mem::replace(&mut self.nav, previous);
        self.visual_selection = None;
        if forward {
            self.back.push(old);
        } else {
            self.forward.push(old);
        }
        self.auto_fit = self.in_connection_canvas() && self.nav.overview_camera().is_none();
        self.changed();
        self.graph_interaction.center_after_layout = false;
    }

    pub fn request(&self) -> Option<Request> {
        let graph = self.graph.as_ref()?;
        Some(Request {
            focus_target: self.nav.focus_target.clone(),
            expanded: self.nav.expanded.clone(),
            scope: self.nav.scope(graph),
            direction: self.nav.direction,
            depth: self.nav.depth,
            filter: self.nav.filter.clone(),
            page: self.nav.page,
        })
    }

    pub fn refresh_neighbors(&mut self) {
        self.request_neighbors();
    }

    pub fn session(&self) -> SavedSession {
        let mut navigation = self.nav.clone();
        navigation.camera = self
            .graph_interaction
            .boundary_trace
            .base_camera(navigation.camera);
        if self.view_is_current() {
            navigation.save_overview_camera();
            if self.in_connection_listing()
                && let Some(offset) = self.connection_listing.offset()
            {
                navigation.set_listing_offset(Some(offset));
            }
        }
        SavedSession {
            recent_projects: self.recent_projects.clone(),
            active_folder: self.project_open.folder.clone(),
            linked_roots: self.project_open.linked_roots.clone(),
            presentation_cache: self.presentation_cache.clone(),
            graph_context: self
                .query_context
                .as_ref()
                .map(|context| context.descriptor.clone()),
            root: self.root.text.clone(),
            selected_builds: self
                .targets
                .iter()
                .filter(|choice| choice.selected)
                .map(|choice| choice.target.path.clone())
                .collect(),
            selected_targets: Some(
                self.targets
                    .iter()
                    .filter(|choice| choice.selected)
                    .map(|choice| choice.target.identity())
                    .collect(),
            ),
            cargo_options: self.cargo_options.clone(),
            navigation,
            presentation: self.ui.preferences(),
        }
    }

    pub fn cancel_analysis(&mut self) {
        if let Some(purpose) = self.freshness.cancel_pending_manual() {
            self.status = "Manual analysis cancelled; previous graph preserved".into();
            purpose.failed(self, self.status.clone());
            return;
        }
        self.cancel.store(true, Ordering::Release);
        self.status = "Cancelling analysis; the previous graph is preserved".into();
    }

    pub fn root_edited(&mut self) {
        self.stop_selected_refresh();
        if let Some(purpose) = self.freshness.cancel_pending_manual() {
            purpose.failed(self, "Project changed before analysis started".into());
        }
        self.jobs.file_focus_cancel.store(true, Ordering::Release);
        self.jobs.file_focus.cancel();
        self.root_was_edited = true;
        self.dirty_session = true;
    }

    pub fn view_is_current(&self) -> bool {
        self.visible_revision == Some((self.epoch, self.revision))
    }

    pub fn step_neighbors(&mut self, incoming: bool, forward: bool) {
        let index = usize::from(!incoming);
        let count = if incoming {
            self.neighbors.0.len()
        } else {
            self.neighbors.1.len()
        };
        self.neighbor_pages[index] = next_page(self.neighbor_pages[index], count, forward);
    }

    pub fn step_relationships(&mut self, forward: bool) {
        self.relationship_page =
            next_page(self.relationship_page, self.relationships.len(), forward);
    }
}

pub const RESULT_PAGE_SIZE: usize = 30;

impl Drop for State {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Release);
    }
}

fn next_page(current: usize, count: usize, forward: bool) -> usize {
    if forward {
        (current + 1).min(count.saturating_sub(1) / RESULT_PAGE_SIZE)
    } else {
        current.saturating_sub(1)
    }
}
