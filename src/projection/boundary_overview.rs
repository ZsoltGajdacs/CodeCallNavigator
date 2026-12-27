//! Geometry for the desktop Boundaries Overview templates.
use super::GraphView;
use anyhow::{Result, ensure};
use codecallnavigator::architecture::style::Style;
use std::sync::atomic::{AtomicBool, Ordering};

#[path = "boundary_overview/call_map.rs"]
pub(crate) mod call_map;
#[cfg(test)]
#[path = "boundary_overview/call_map_layout.rs"]
mod call_map_layout;
#[cfg(test)]
#[path = "boundary_overview/call_map_measure.rs"]
pub(crate) mod call_map_measure;
#[path = "boundary_overview/headings.rs"]
mod headings;
#[cfg(test)]
#[path = "boundary_overview/map_geometry.rs"]
mod map_geometry;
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

use call_map::Map;
pub(crate) use topology::Area as MapEndpoint;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum LayoutKind {
    #[default]
    Adaptive,
    VerticalSlice,
    FunctionalCoreImperativeShell,
    CallMap,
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
            Self::Adaptive | Self::FunctionalCoreImperativeShell | Self::CallMap => {
                placement_members::HEADER
            }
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
    pub(crate) map: Option<Map>,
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

pub(crate) fn layout(view: GraphView, cancel: &AtomicBool) -> Result<GraphView> {
    check_cancel(cancel)?;
    let topology = topology::Topology::new(&view);
    let layout = view
        .boundary_overview
        .as_ref()
        .map_or(LayoutKind::Adaptive, |overview| overview.layout);
    if layout == LayoutKind::CallMap {
        return call_map::layout(view, topology, cancel);
    }
    let placement = placement::Placement::new(&view, &topology, layout, cancel)?;
    expanded_view(view, &topology, placement, cancel)
}

fn expanded_view(
    mut view: GraphView,
    topology: &topology::Topology,
    placement: placement::Placement,
    cancel: &AtomicBool,
) -> Result<GraphView> {
    let layout = placement.layout;
    let bundles = routing::route(&mut view, topology, &placement, cancel)?;
    #[cfg(test)]
    let crossing_counts = placement.crossing_counts;
    let mut overview = BoundaryOverview {
        layout,
        relationships: std::sync::Arc::new(relationships::Index::new(&view)),
        bundles,
        headings: headings::compact(&view.boundary_boxes),
        trace: None,
        map: None,
        #[cfg(test)]
        crossing_counts,
    };
    overview.trace = Some(std::sync::Arc::new(trace::Input::new(
        &view, topology, &placement, &overview,
    )));
    placement.apply(&mut view, topology);
    view.boundary_overview = Some(overview);
    Ok(view)
}

#[cfg(test)]
pub(crate) fn expanded_call_comparison(
    view: GraphView,
    connection_driven: bool,
    cancel: &AtomicBool,
) -> Result<GraphView> {
    let topology = topology::Topology::new(&view);
    let placement = if connection_driven {
        placement::Placement::connection_driven(&view, &topology, cancel)?
    } else {
        placement::Placement::new(&view, &topology, LayoutKind::Adaptive, cancel)?
    };
    expanded_view(view, &topology, placement, cancel)
}

fn check_cancel(cancel: &AtomicBool) -> Result<()> {
    ensure!(
        !cancel.load(Ordering::Relaxed),
        "Boundary Overview layout canceled"
    );
    Ok(())
}
