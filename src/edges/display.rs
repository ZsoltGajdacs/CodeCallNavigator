//! Shared route enumeration in paint order for rendering and pointer picking.
use super::{
    Style,
    boundary_bundles::{Display, EdgeLayer},
    cache::{GeometryCache, RouteSlot},
    prepared::{Paint, Route},
    viewport::Viewport,
};
use crate::{app::State, graph_emphasis::GraphEmphasis};
use rune_kit::Kit;

pub(super) struct VisibleRoutes<'a> {
    state: &'a State,
    emphasis: &'a GraphEmphasis,
    display: Display<'a>,
    paint: Paint,
}

impl<'a> VisibleRoutes<'a> {
    pub(super) fn new(state: &'a State, emphasis: &'a GraphEmphasis) -> Self {
        let zoom = state.nav.camera.zoom;
        let paint = Paint {
            pan: state.nav.camera.pan,
            viewport: Viewport::new(state.viewport),
            detail_scale: if state.graph_view.call_map().is_some() {
                (zoom / 0.5).clamp(0.3, 1.0)
            } else if state.graph_view.connection_overview {
                (zoom / 0.5).clamp(0.2, 1.0)
            } else {
                1.0
            },
        };
        Self {
            state,
            emphasis,
            display: Display::new(state, emphasis),
            paint,
        }
    }

    pub(super) fn paint(&self) -> Paint {
        self.paint
    }

    pub(super) fn style(&self, displayed: DisplayedRoute, kit: &Kit) -> Style {
        let state = self.state;
        match displayed {
            DisplayedRoute::Bundle(index) => self.display.bundle_style(index, kit),
            DisplayedRoute::Edge(index, layer) => {
                let edge = &state.graph_view.edges[index];
                let motion = &state.graph_motion;
                let opacity = layer.opacity(self.emphasis, index)
                    * motion.edge_opacity(index)
                    * motion.opacity(edge.from).min(motion.opacity(edge.to));
                layer.style(edge, kit, opacity)
            }
        }
    }

    pub(super) fn compact(&self) -> bool {
        self.display.compact()
    }

    pub(super) fn fold<T>(
        &self,
        initial: T,
        mut visit: impl FnMut(T, DisplayedRoute, &Route) -> T,
    ) -> T {
        let state = self.state;
        let mut cache = state.edge_geometry.borrow_mut();
        cache.prepare(
            &state.graph_view,
            state.nav.camera.zoom,
            state.canvas_geometry().revision(),
        );

        let result = self.fold_bundles(initial, &mut cache, &mut visit);
        if state.graph_view.call_map().is_some() {
            result
        } else {
            self.fold_edges(result, &mut cache, &mut visit)
        }
    }

    fn fold_bundles<T>(
        &self,
        mut result: T,
        cache: &mut GeometryCache,
        visit: &mut impl FnMut(T, DisplayedRoute, &Route) -> T,
    ) -> T {
        let Some(overview) = &self.state.graph_view.boundary_overview else {
            return result;
        };
        let geometry = self.state.canvas_geometry();
        let layered = self.state.map_selection().is_some();
        let layers = [false, true].into_iter().take(if layered { 2 } else { 1 });
        let bundles = layers.flat_map(|foreground| {
            overview
                .bundles
                .iter()
                .enumerate()
                .filter(move |&(index, bundle)| {
                    self.display.bundle_visible(index, bundle)
                        && (!layered || self.display.bundle_relevant(bundle) == foreground)
                })
        });
        for (index, _) in bundles {
            let slot = RouteSlot::Bundle(index);
            if let Some(route) = cache.route(slot, geometry.bundle_points(index), self.paint) {
                result = visit(result, DisplayedRoute::Bundle(index), route);
            }
        }
        result
    }

    fn fold_edges<T>(
        &self,
        mut result: T,
        cache: &mut GeometryCache,
        visit: &mut impl FnMut(T, DisplayedRoute, &Route) -> T,
    ) -> T {
        let geometry = self.state.canvas_geometry();
        // Paint context before bright call lines so highlights remain visible at crossings.
        for emphasized in [false, true] {
            for index in 0..self.state.graph_view.edges.len() {
                let Some(layer) = self
                    .display
                    .edge_layer(index, cache.placement(index))
                    .filter(|layer| layer.emphasized(self.emphasis, index) == emphasized)
                else {
                    continue;
                };
                let slot = RouteSlot::Edge(index);
                if let Some(route) = cache.route(slot, geometry.edge_points(index), self.paint) {
                    result = visit(result, DisplayedRoute::Edge(index, layer), route);
                }
            }
        }
        result
    }
}

pub(super) enum DisplayedRoute {
    Edge(usize, EdgeLayer),
    Bundle(usize),
}

impl DisplayedRoute {
    pub(super) fn slot(&self) -> RouteSlot {
        match *self {
            Self::Edge(index, _) => RouteSlot::Edge(index),
            Self::Bundle(index) => RouteSlot::Bundle(index),
        }
    }
}
