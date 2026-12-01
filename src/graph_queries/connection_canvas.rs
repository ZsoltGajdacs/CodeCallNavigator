//! Validate complete connection graphs against the desktop's saved generation.
use super::*;
use crate::navigation::ViewMode;
use codecallnavigator::query::{
    EntryPointOverview, EntryPointSelection, InvocationBoundaryOverview,
    InvocationBoundarySelection,
};
use projection::{GraphView, connection_overview};

pub(crate) struct ConnectionCanvasScope {
    pub view: ViewMode,
    pub depth: Option<u32>,
    pub architecture_mode: codecallnavigator::architecture::style::Mode,
}

impl GraphQueries {
    pub(crate) fn connection_canvas(
        &self,
        scope: ConnectionCanvasScope,
        filter: &Filter,
        cancel: &AtomicBool,
    ) -> Result<GraphView> {
        let ConnectionCanvasScope {
            view,
            depth,
            architecture_mode,
        } = scope;
        match view {
            ViewMode::EntryPoints => {
                let overview: EntryPointOverview =
                    self.entry_request(EntryPointSelection::Overview { depth }, filter, cancel)?;
                validate_indices(
                    &self.graph,
                    &overview.snapshot_nodes,
                    &overview.snapshot_edges,
                )?;
                connection_overview::entry_points(&self.graph, overview)
            }
            ViewMode::Boundaries => {
                let (view, summary) = self
                    .architecture(architecture_mode, filter, cancel)?
                    .canvas(depth)?;
                if let Some(view) = view {
                    return Ok(view);
                }
                let overview: InvocationBoundaryOverview = self.boundary_request(
                    InvocationBoundarySelection::Overview { depth },
                    filter,
                    cancel,
                )?;
                validate_indices(&self.graph, &[], &overview.snapshot_edges)?;
                let mut view = connection_overview::boundaries(&self.graph, overview)?;
                view.architecture_summary = summary;
                Ok(view)
            }
            ViewMode::Project => unreachable!("Project uses the existing render selection"),
        }
    }
}
