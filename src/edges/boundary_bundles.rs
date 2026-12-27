//! Boundary Overview presentation over the original class connectors.
use super::{Style, cache::EdgePlacement, direct_call};
use crate::{
    app::State,
    camera::OVERVIEW_DETAIL_ZOOM,
    graph_emphasis::GraphEmphasis,
    projection::{
        ViewEdge,
        boundary_overview::{Bundle, LayoutKind, MapEndpoint},
    },
    theme,
};
use rune::Color;
use rune_kit::Kit;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BundleKind {
    Direct,
    Mixed,
    Uncertain,
}

impl BundleKind {
    pub(crate) fn of(bundle: &Bundle, edges: &[ViewEdge]) -> Self {
        let direct = bundle
            .edges
            .iter()
            .filter(|&&index| direct_call(edges[index].classification))
            .count();
        if direct == 0 {
            Self::Uncertain
        } else if direct == bundle.edges.len() {
            Self::Direct
        } else {
            Self::Mixed
        }
    }

    pub(crate) fn color(self, k: &Kit) -> Color {
        if self == Self::Uncertain {
            theme::uncertain(k)
        } else {
            theme::boundary_connector(k)
        }
    }
}

pub(super) struct Display<'a> {
    state: &'a State,
    emphasis: &'a GraphEmphasis,
    compact: bool,
    slice_calls: bool,
    expanded: Option<usize>,
    selected_edge: Option<usize>,
    target_emphasis: bool,
}

impl<'a> Display<'a> {
    pub(super) fn new(state: &'a State, emphasis: &'a GraphEmphasis) -> Self {
        let detail = state.nav.camera.zoom >= OVERVIEW_DETAIL_ZOOM;
        let overview = state.graph_view.boundary_overview.as_ref();
        let expanded = state.expanded_boundary_bundle();
        let selected_edge = state.overview_edge_selection();
        let target_emphasis = selected_edge.is_some()
            || state.overview_box_selected()
            || state.map_selection().is_some();
        let slice_calls = overview.is_some_and(|view| view.layout == LayoutKind::VerticalSlice)
            && detail
            && expanded.is_none()
            && (!state.overview_has_selection() || target_emphasis);
        Self {
            state,
            emphasis,
            compact: !detail && overview.is_some(),
            slice_calls,
            expanded,
            selected_edge,
            target_emphasis,
        }
    }

    pub(super) fn edge_layer(&self, index: usize, placement: EdgePlacement) -> Option<EdgeLayer> {
        if self.selected_edge == Some(index) {
            return Some(EdgeLayer::Traced);
        }
        match placement {
            EdgePlacement::Internal => self.internal_layer(index),
            EdgePlacement::Bundled(bundle) if self.expanded == Some(bundle) => {
                Some(self.expanded_layer(index))
            }
            EdgePlacement::Bundled(_) => None,
            EdgePlacement::Original if self.expanded.is_some() => Some(EdgeLayer::Context),
            EdgePlacement::Original => Some(EdgeLayer::Original),
        }
    }

    fn internal_layer(&self, index: usize) -> Option<EdgeLayer> {
        if self.emphasis.edge_incident(index) {
            return Some(EdgeLayer::Traced);
        }
        (self.slice_calls && direct_call(self.state.graph_view.edges[index].classification))
            .then_some(EdgeLayer::Slice)
    }

    fn expanded_layer(&self, index: usize) -> EdgeLayer {
        if !self.target_emphasis {
            EdgeLayer::Expanded
        } else if self.emphasis.edge_incident(index) {
            EdgeLayer::Traced
        } else {
            EdgeLayer::Context
        }
    }

    pub(super) fn compact(&self) -> bool {
        self.compact
    }

    pub(super) fn bundle_visible(&self, index: usize, bundle: &Bundle) -> bool {
        let selected_singleton =
            bundle.edges.len() == 1 && self.selected_edge == bundle.edges.first().copied();
        self.expanded != Some(index) && !selected_singleton
    }

    pub(super) fn bundle_style(&self, index: usize, kit: &Kit) -> Style {
        let view = &self.state.graph_view;
        let bundle = &view
            .boundary_overview
            .as_ref()
            .expect("Display enumerated an Overview bundle")
            .bundles[index];
        let kind = BundleKind::of(bundle, &view.edges);
        let color = kind.color(kit);
        let relevant = self.bundle_relevant(bundle);
        let highlighted = self.target_emphasis && relevant;
        let stroke = if let Some(map) = view.call_map() {
            let between_boundaries = map.routes[index]
                .endpoints
                .iter()
                .all(|area| matches!(area, MapEndpoint::Boundary(_)));
            map_stroke(
                self.state.nav.camera.zoom,
                between_boundaries,
                highlighted,
                relevant,
            )
        } else {
            self.overview_stroke(highlighted, relevant)
        };
        Style {
            color: color.alpha(color.a * stroke.opacity),
            width: stroke.width,
            dashed: kind == BundleKind::Uncertain,
        }
    }

    fn overview_stroke(&self, highlighted: bool, relevant: bool) -> Stroke {
        let opacity = if highlighted {
            1.0
        } else if self.expanded.is_some() || !relevant {
            0.16
        } else {
            0.82
        };
        Stroke {
            opacity,
            width: if highlighted { 3.0 } else { 2.25 },
        }
    }

    pub(super) fn bundle_relevant(&self, bundle: &Bundle) -> bool {
        bundle
            .edges
            .iter()
            .any(|&edge| self.emphasis.edge_emphasized(edge))
    }
}

struct Stroke {
    opacity: f32,
    width: f32,
}

fn map_stroke(zoom: f32, between_boundaries: bool, highlighted: bool, relevant: bool) -> Stroke {
    let detail = ((zoom - 0.1) / 0.6).clamp(0.0, 1.0);
    let base = if between_boundaries { 0.42 } else { 0.16 };
    let opacity = if highlighted {
        1.0
    } else if relevant {
        base + detail * 0.25
    } else {
        0.10
    };
    Stroke {
        opacity,
        width: if highlighted {
            3.0
        } else {
            1.25 + 0.45 * detail
        },
    }
}

pub(super) enum EdgeLayer {
    Original,
    Context,
    Expanded,
    Slice,
    Traced,
}

impl EdgeLayer {
    pub(super) fn style(&self, edge: &ViewEdge, kit: &Kit, opacity: f32) -> Style {
        let mut style = super::style(edge, kit, opacity);
        if matches!(self, Self::Traced) {
            style.width = style.width.max(2.6);
        }
        if matches!(self, Self::Slice | Self::Traced) && direct_call(edge.classification) {
            style.color = theme::boundary_connector(kit).alpha(opacity);
        }
        style
    }

    pub(super) fn emphasized(&self, emphasis: &GraphEmphasis, index: usize) -> bool {
        match self {
            Self::Original | Self::Slice => emphasis.edge_emphasized(index),
            Self::Context => false,
            Self::Expanded | Self::Traced => true,
        }
    }

    pub(super) fn opacity(&self, emphasis: &GraphEmphasis, index: usize) -> f32 {
        match self {
            Self::Original | Self::Slice => emphasis.edge_opacity(index),
            Self::Context => 0.16,
            Self::Expanded | Self::Traced => 1.0,
        }
    }
}
