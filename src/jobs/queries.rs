//! Generation-bound graph query jobs and presentation-result installation.
use crate::{
    app::{RESULT_PAGE_SIZE, State},
    graph_queries::{ConnectionCanvasScope, GraphQueries},
    navigation::{GraphPresentation, Navigation, ViewMode},
    projection::{self, GraphView, Request},
};
use codecallnavigator::{graph::GraphIndex, query::EntryPointSelection, search::ClassIdentity};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

pub struct NeighborOutput {
    pub epoch: u64,
    pub revision: u64,
    pub selected: u32,
    pub result: Result<crate::graph_queries::Inspection, String>,
}

enum LayoutTarget {
    Project(Arc<GraphIndex>),
    Entry {
        symbol: String,
        witness: Vec<String>,
    },
    Boundary(ClassIdentity),
    ArchitectureBoundary {
        mode: codecallnavigator::architecture::style::Mode,
        group: String,
        build_module_focus_all: bool,
    },
    Overview(ConnectionCanvasScope),
}

impl LayoutTarget {
    fn from_navigation(nav: &Navigation, graph: Arc<GraphIndex>) -> Option<Self> {
        match nav.presentation() {
            GraphPresentation::Project => Some(Self::Project(graph)),
            GraphPresentation::Overview(view) => Some(Self::Overview(ConnectionCanvasScope {
                view,
                depth: nav.overview_depth(view),
                architecture_mode: nav.boundary_style,
            })),
            GraphPresentation::Listing(_) => None,
            GraphPresentation::Focused if nav.view == ViewMode::EntryPoints => {
                nav.entry_point.clone().map(|symbol| Self::Entry {
                    symbol,
                    witness: nav.entry_witness.clone(),
                })
            }
            GraphPresentation::Focused => {
                if let Some(group) = nav.architecture_group.clone() {
                    Some(Self::ArchitectureBoundary {
                        mode: nav.boundary_style,
                        group,
                        build_module_focus_all: nav.build_module_focus_all,
                    })
                } else {
                    nav.boundary_gateway.clone().map(Self::Boundary)
                }
            }
        }
    }

    fn project(
        self,
        queries: &GraphQueries,
        request: &Request,
        cancel: &AtomicBool,
    ) -> anyhow::Result<GraphView> {
        match self {
            Self::Project(graph) => queries
                .render(request, cancel)
                .map(|selection| projection::project_prepared(&graph, request, selection)),
            Self::Entry { symbol, witness } => queries.entry_focus(
                EntryPointSelection::Focus {
                    symbol,
                    depth: request.depth,
                    witness,
                },
                &request.filter,
                cancel,
            ),
            Self::Boundary(gateway) => queries.boundary_focus(&gateway, request, cancel),
            Self::ArchitectureBoundary {
                mode,
                group,
                build_module_focus_all,
            } => queries.architecture(mode, &request.filter, cancel)?.focus(
                &group,
                request,
                build_module_focus_all,
            ),
            Self::Overview(scope) => queries.connection_canvas(scope, &request.filter, cancel),
        }
    }
}

impl State {
    pub(crate) fn cancel_graph_layout(&mut self) {
        self.connection_listing.stop();
        self.jobs.layout_cancel.store(true, Ordering::Release);
        self.jobs.layout.cancel();
    }

    pub fn request_layout(&mut self) {
        self.needs_layout = false;
        self.cancel_graph_layout();
        let (Some(graph), Some(request)) = (self.graph.clone(), self.request()) else {
            return;
        };
        if let GraphPresentation::Listing(view) = self.nav.presentation() {
            self.request_connection_listing(view);
            return;
        }
        if self.in_connection_canvas() {
            // The placeholder drops view-local interaction state. A depth
            // selection is for the matching result, so carry it past loading.
            let depth_selection = self.take_boundary_depth_selection();
            self.replace_graph_view(GraphView::default());
            self.retain_boundary_for_depth_change(depth_selection);
        }
        if self.layout_project_scene(&graph, &request) {
            return;
        }
        let Some(target) = LayoutTarget::from_navigation(&self.nav, graph) else {
            return;
        };
        self.start_layout(target, request);
    }

    fn start_layout(&mut self, target: LayoutTarget, request: Request) {
        let dot = self.runtime.as_ref().map(|runtime| runtime.dot.clone());
        let Some(queries) = self.layout_queries() else {
            return;
        };
        self.jobs.layout_cancel = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let cancel = self.jobs.layout_cancel.clone();
        let epoch = self.epoch;
        let revision = self.revision;
        let first_layout = self.visible_revision.is_none();
        let metrics = first_layout
            .then(|| self.analysis_metrics.clone())
            .flatten();
        self.jobs.layout.request(request, move |request| {
            let _scope = metrics
                .as_ref()
                .map(codecallnavigator::metrics::Metrics::enter);
            let _timer = codecallnavigator::metrics::stage(if first_layout {
                "initial_layout"
            } else {
                "layout"
            });
            let result = target
                .project(&queries, &request, &cancel)
                .and_then(|view| layout_graph(view, dot.as_deref(), &cancel))
                .map_err(|error| format!("{error:#}"));
            (epoch, revision, result)
        });
    }

    fn layout_project_scene(&mut self, graph: &GraphIndex, request: &Request) -> bool {
        if !self.scene || self.nav.view != ViewMode::Project {
            return false;
        }
        let mut view = crate::fixture_queries::project(graph, request);
        crate::scenes::position(&mut view);
        self.complete_graph_layout(view);
        true
    }

    fn layout_queries(&mut self) -> Option<GraphQueries> {
        match self.graph_queries() {
            Ok(queries) => Some(queries),
            Err(error) => {
                self.warning = error;
                None
            }
        }
    }

    pub fn request_neighbors(&mut self) {
        self.neighbors = (Vec::new(), Vec::new());
        self.relationships.clear();
        self.relationship_classifications.clear();
        let Some(node) = self.selected() else {
            return;
        };
        let filter = self.nav.filter.clone();
        let epoch = self.epoch;
        let revision = self.revision;
        let queries = match self.graph_queries() {
            Ok(queries) => queries,
            Err(error) => {
                self.warning = error;
                return;
            }
        };
        self.jobs.neighbors_cancel.store(true, Ordering::Release);
        self.jobs.neighbors_cancel = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let cancel = self.jobs.neighbors_cancel.clone();
        self.jobs
            .neighbors
            .request(node, move |node| NeighborOutput {
                epoch,
                revision,
                selected: node,
                result: queries
                    .inspect(node, &filter, &cancel)
                    .map_err(|error| format!("{error:#}")),
            });
    }
}

pub(crate) fn layout_graph(
    mut view: projection::GraphView,
    dot: Option<&std::path::Path>,
    cancel: &std::sync::atomic::AtomicBool,
) -> anyhow::Result<projection::GraphView> {
    if view.boundary_overview.is_some() && dot.is_none() {
        return projection::boundary_overview::layout(view, cancel);
    }
    match dot {
        Some(dot) => projection::geometry::layout_cancellable(view, dot, cancel),
        None => {
            if view.connection_overview {
                projection::connection_fixture::position(&mut view);
            } else {
                crate::scenes::position(&mut view);
            }
            Ok(view)
        }
    }
}

pub(super) fn poll_graph(state: &mut State) -> bool {
    poll_layout(state)
        | crate::search::poll(state)
        | poll_neighbors(state)
        | crate::graph_interaction::poll_file_focus(state)
}

fn poll_layout(state: &mut State) -> bool {
    let Some((epoch, revision, result)) = state.jobs.layout.take() else {
        return false;
    };
    if epoch != state.epoch || revision != state.revision {
        return false;
    }
    finish_initial_metrics(state);
    match result {
        Ok(view) => complete_layout(state, view),
        Err(error) => layout_error(state, error),
    }
    true
}

fn complete_layout(state: &mut State, view: projection::GraphView) {
    state.complete_graph_layout(view);
}

pub(crate) fn finish_initial_metrics(state: &State) {
    if state.visible_revision.is_some() {
        return;
    }
    if let Some(metrics) = &state.analysis_metrics {
        metrics.finish();
    }
}

fn layout_error(state: &mut State, error: String) {
    state.warning = error;
}

fn poll_neighbors(state: &mut State) -> bool {
    let Some(output) = state.jobs.neighbors.take() else {
        return false;
    };
    if (output.epoch, output.revision, Some(output.selected))
        != (state.epoch, state.revision, state.selected())
    {
        return false;
    }
    let result = match output.result {
        Ok(result) => result,
        Err(error) => {
            state.warning = error;
            return true;
        }
    };
    state.neighbors = (result.incoming, result.outgoing);
    state.relationships = result.relationships;
    state.relationship_classifications = result.classifications;
    state.neighbor_pages[0] =
        state.neighbor_pages[0].min(state.neighbors.0.len().saturating_sub(1) / RESULT_PAGE_SIZE);
    state.neighbor_pages[1] =
        state.neighbor_pages[1].min(state.neighbors.1.len().saturating_sub(1) / RESULT_PAGE_SIZE);
    state.relationship_page = state
        .relationship_page
        .min(state.relationships.len().saturating_sub(1) / RESULT_PAGE_SIZE);
    state.selected_edge = state
        .selected_edge
        .filter(|edge| state.relationships.contains(edge));
    true
}
