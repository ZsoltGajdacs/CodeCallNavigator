//! Prepared route hulls and screen geometry for the current canvas layout.
use super::{Route, geometry, prepared::Paint};
use crate::projection::{GraphView, boundary_overview::Bundle};

#[cfg(test)]
#[path = "cache_tests.rs"]
mod tests;

#[derive(Default)]
pub struct GeometryCache {
    zoom: Option<f32>,
    geometry_revision: u64,
    edges: Vec<CachedRoute>,
    bundles: Vec<CachedRoute>,
    placement: Vec<EdgePlacement>,
    #[cfg(test)]
    pub builds: usize,
}

impl GeometryCache {
    pub(super) fn prepare(&mut self, view: &GraphView, zoom: f32, geometry_revision: u64) {
        let bundles = view
            .boundary_overview
            .as_ref()
            .map_or(&[][..], |overview| overview.bundles.as_slice());
        let geometry_changed = self.geometry_revision != geometry_revision;
        if self.zoom.is_none() || !self.matches_counts(view.edges.len(), bundles.len()) {
            self.edges = empty_slots(view.edges.len());
            self.bundles = empty_slots(bundles.len());
            self.placement = edge_placement(view, bundles);
        } else if self.zoom == Some(zoom) && !geometry_changed {
            return;
        } else {
            self.invalidate_routes(geometry_changed);
        }
        self.zoom = Some(zoom);
        self.geometry_revision = geometry_revision;
        #[cfg(test)]
        {
            self.builds += 1;
        }
    }

    fn invalidate_routes(&mut self, world_changed: bool) {
        for slot in self.edges.iter_mut().chain(&mut self.bundles) {
            slot.route = None;
            if world_changed {
                slot.hull = None;
            }
        }
    }

    fn matches_counts(&self, edges: usize, bundles: usize) -> bool {
        self.edges.len() == edges && self.bundles.len() == bundles
    }

    pub(super) fn placement(&self, edge: usize) -> EdgePlacement {
        self.placement.get(edge).copied().unwrap_or_default()
    }

    pub(super) fn route(
        &mut self,
        slot: RouteSlot,
        points: &[[f32; 2]],
        paint: Paint,
    ) -> Option<&Route> {
        let route = match slot {
            RouteSlot::Edge(index) => self.edges.get_mut(index),
            RouteSlot::Bundle(index) => self.bundles.get_mut(index),
        }?;
        route.visible(points, self.zoom?, paint)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RouteSlot {
    Edge(usize),
    Bundle(usize),
}

#[derive(Clone, Copy, Default)]
pub(super) enum EdgePlacement {
    #[default]
    Original,
    Internal,
    Bundled(usize),
}

fn edge_placement(view: &GraphView, bundles: &[Bundle]) -> Vec<EdgePlacement> {
    if view.boundary_overview.is_none() {
        return Vec::new();
    }
    // Every crossing belongs to one bundle, including singleton crossings.
    let mut placement = vec![EdgePlacement::Internal; view.edges.len()];
    for (index, bundle) in bundles.iter().enumerate() {
        for &edge in &bundle.edges {
            placement[edge] = EdgePlacement::Bundled(index);
        }
    }
    placement
}

#[derive(Default)]
struct CachedRoute {
    hull: Option<[f32; 4]>,
    route: Option<Route>,
}

impl CachedRoute {
    fn visible(&mut self, points: &[[f32; 2]], zoom: f32, paint: Paint) -> Option<&Route> {
        let hull = self
            .hull
            .get_or_insert_with(|| geometry::bounds(points))
            .map(|point| point * zoom);
        paint
            .viewport
            .intersects(hull, paint.pan)
            .then(|| &*self.route.get_or_insert_with(|| Route::new(points, zoom)))
    }
}

fn empty_slots(count: usize) -> Vec<CachedRoute> {
    std::iter::repeat_with(CachedRoute::default)
        .take(count)
        .collect()
}
