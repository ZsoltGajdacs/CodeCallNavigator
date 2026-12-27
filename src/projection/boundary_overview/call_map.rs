//! Compact endpoints and directed crossing summaries for Call boundaries.
use super::{
    BoundaryOverview, GraphView, LayoutKind, Rect, check_cancel,
    placement::Placement,
    routing,
    topology::{Area, Topology},
};
use anyhow::Result;
use std::{collections::BTreeMap, sync::atomic::AtomicBool};

#[derive(Clone, Debug)]
pub(crate) struct Map {
    pub(crate) endpoints: Vec<Area>,
    pub(crate) routes: Vec<MapRoute>,
}

impl Map {
    pub(crate) fn overlaps_endpoint(
        &self,
        view: &GraphView,
        origin: [f32; 2],
        size: [f32; 2],
    ) -> bool {
        self.endpoints.iter().any(|endpoint| {
            let (top, extent) = endpoint.rect(view);
            (0..2).all(|axis| {
                origin[axis] < top[axis] + extent[axis] && top[axis] < origin[axis] + size[axis]
            })
        })
    }
}

#[derive(Clone, Debug)]
pub(crate) struct MapRoute {
    pub(crate) endpoints: [Area; 2],
    pub(crate) class_pairs: Vec<ClassLink>,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct ClassLink {
    pub(crate) classes: [usize; 2],
    pub(crate) snapshot_edge: Option<u32>,
}

impl GraphView {
    pub(crate) fn call_map(&self) -> Option<&Map> {
        self.boundary_overview.as_ref()?.map.as_ref()
    }
}

impl Area {
    pub(crate) fn name(self, view: &GraphView) -> &str {
        match self {
            Self::Boundary(index) => {
                let name = &view.boundary_boxes[index].name;
                name.strip_suffix(" boundary").unwrap_or(name)
            }
            Self::Class(index) => &view.nodes[index].label,
        }
    }

    pub(crate) fn rect(self, view: &GraphView) -> ([f32; 2], [f32; 2]) {
        match self {
            Self::Boundary(index) => {
                let area = &view.boundary_boxes[index];
                (area.position, area.size)
            }
            Self::Class(index) => {
                let node = &view.nodes[index];
                (node.position, node.size)
            }
        }
    }
}

pub(super) fn layout(
    view: GraphView,
    topology: Topology,
    cancel: &AtomicBool,
) -> Result<GraphView> {
    let input = MapInput::new(&view, &topology, cancel)?;
    let placement = Placement::summaries(&input.cards, &topology, cancel)?;
    let bundles = routing::map::bundles(&topology, &placement.areas, cancel)?;
    Ok(PlacedMap {
        areas: placement.areas,
        bundles,
        size: placement.size,
    }
    .apply(view, input.map))
}

struct MapInput {
    cards: Vec<Rect>,
    map: Map,
}

impl MapInput {
    fn new(view: &GraphView, topology: &Topology, cancel: &AtomicBool) -> Result<Self> {
        let cards = topology
            .areas
            .iter()
            .map(|&area| endpoint_rect(area, view))
            .collect();
        let routes = topology
            .crossings
            .iter()
            .map(|crossing| {
                check_cancel(cancel)?;
                Ok(MapRoute {
                    endpoints: [crossing.from, crossing.to].map(|index| topology.areas[index]),
                    class_pairs: class_pairs(view, &crossing.edges),
                })
            })
            .collect::<Result<_>>()?;
        Ok(Self {
            cards,
            map: Map {
                endpoints: topology.areas.clone(),
                routes,
            },
        })
    }
}

struct PlacedMap {
    areas: Vec<Rect>,
    bundles: Vec<super::Bundle>,
    size: [f32; 2],
}

impl PlacedMap {
    fn apply(self, mut view: GraphView, map: Map) -> GraphView {
        for (&area, rect) in map.endpoints.iter().zip(self.areas) {
            super::placement::apply_area(&mut view, area, rect);
        }
        view.size = self.size;
        view.boundary_overview = Some(BoundaryOverview {
            layout: LayoutKind::CallMap,
            bundles: self.bundles,
            map: Some(map),
            ..Default::default()
        });
        view
    }
}

fn class_pairs(view: &GraphView, edges: &[usize]) -> Vec<ClassLink> {
    let mut links = BTreeMap::new();
    for &index in edges {
        let edge = &view.edges[index];
        let sample = links.entry([edge.from, edge.to]).or_insert(None);
        if sample.is_none() {
            *sample = edge.snapshot_edges.first().copied();
        }
    }
    links
        .into_iter()
        .map(|(classes, snapshot_edge)| ClassLink {
            classes,
            snapshot_edge,
        })
        .collect()
}

fn endpoint_rect(area: Area, view: &GraphView) -> Rect {
    let (minimum, height, pitch) = match area {
        Area::Boundary(_) => (180.0_f32, 76.0, 11.0),
        Area::Class(_) => (110.0_f32, 32.0, 9.0),
    };
    Rect {
        origin: [0.0; 2],
        size: [
            minimum.max(area.name(view).chars().count() as f32 * pitch + 24.0),
            height,
        ],
    }
}
