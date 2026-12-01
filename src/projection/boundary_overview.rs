//! Geometry for the expanded Boundaries Overview.
use super::GraphView;
use anyhow::{Result, ensure};
use codecallnavigator::architecture::style::Style;
use std::sync::atomic::{AtomicBool, Ordering};

#[path = "boundary_overview/headings.rs"]
mod headings;
#[path = "boundary_overview/placement.rs"]
mod placement;
#[path = "boundary_overview/placement_areas.rs"]
mod placement_areas;
#[path = "boundary_overview/placement_functional_core.rs"]
mod placement_functional_core;
#[path = "boundary_overview/placement_members.rs"]
mod placement_members;
#[path = "boundary_overview/placement_rows.rs"]
mod placement_rows;
#[path = "boundary_overview/placement_vertical_slice.rs"]
mod placement_vertical_slice;
#[path = "boundary_overview/relationships.rs"]
mod relationships;
#[path = "boundary_overview/routing.rs"]
mod routing;
#[path = "boundary_overview/topology.rs"]
mod topology;
#[path = "boundary_overview/trace.rs"]
pub(crate) mod trace;

#[cfg(test)]
#[path = "boundary_overview/tests.rs"]
mod tests;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum LayoutKind {
    #[default]
    Adaptive,
    VerticalSlice,
    FunctionalCoreImperativeShell,
}

impl LayoutKind {
    pub(crate) fn for_style(style: Style) -> Self {
        match style {
            Style::VerticalSlice => Self::VerticalSlice,
            Style::FunctionalCoreImperativeShell => Self::FunctionalCoreImperativeShell,
            _ => Self::Adaptive,
        }
    }

    fn member_header(self) -> f32 {
        match self {
            Self::Adaptive | Self::FunctionalCoreImperativeShell => placement_members::HEADER,
            Self::VerticalSlice => 72.0,
        }
    }

    fn prefers_vertical_ports(self) -> bool {
        matches!(
            self,
            Self::VerticalSlice | Self::FunctionalCoreImperativeShell
        )
    }
}

pub(crate) const SHELL_FRAME_PADDING: f32 = 24.0;

#[derive(Clone, Debug, Default)]
pub(crate) struct BoundaryOverview {
    pub(crate) relationships: std::sync::Arc<relationships::Index>,
    pub(crate) layout: LayoutKind,
    pub(crate) bundles: Vec<Bundle>,
    pub(crate) headings: Vec<String>,
    pub(crate) trace: Option<std::sync::Arc<trace::Input>>,
    #[cfg(test)]
    pub(crate) crossing_counts: [Option<usize>; 2],
}

#[derive(Clone, Debug)]
pub(crate) struct Bundle {
    pub(crate) edges: Vec<usize>,
    pub(crate) points: Vec<[f32; 2]>,
    pub(crate) label: [f32; 2],
}

#[derive(Clone, Copy, Debug)]
struct Rect {
    origin: [f32; 2],
    size: [f32; 2],
}

impl Rect {
    fn end(self, axis: usize) -> f32 {
        self.origin[axis] + self.size[axis]
    }

    fn middle(self, axis: usize) -> f32 {
        self.origin[axis] + self.size[axis] / 2.0
    }
}

pub(crate) fn layout(mut view: GraphView, cancel: &AtomicBool) -> Result<GraphView> {
    check_cancel(cancel)?;
    let topology = topology::Topology::new(&view);
    let layout = view
        .boundary_overview
        .as_ref()
        .map_or(LayoutKind::Adaptive, |overview| overview.layout);
    let placement = placement::Placement::new(&view, &topology, layout, cancel)?;
    let bundles = routing::route(&mut view, &topology, &placement, cancel)?;
    #[cfg(test)]
    let crossing_counts = placement.crossing_counts;
    let mut overview = BoundaryOverview {
        layout,
        relationships: std::sync::Arc::new(relationships::Index::new(&view)),
        bundles,
        headings: headings::compact(&view.boundary_boxes),
        trace: None,
        #[cfg(test)]
        crossing_counts,
    };
    overview.trace = Some(std::sync::Arc::new(trace::Input::new(
        &view, &topology, &placement, &overview,
    )));
    placement.apply(&mut view, &topology);
    view.boundary_overview = Some(overview);
    Ok(view)
}

fn check_cancel(cancel: &AtomicBool) -> Result<()> {
    ensure!(
        !cancel.load(Ordering::Relaxed),
        "Boundary Overview layout canceled"
    );
    Ok(())
}
