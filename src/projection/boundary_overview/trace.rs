//! Immutable, lightweight input for selected-class geometry jobs.
use super::{
    BoundaryOverview, Bundle, GraphView, LayoutKind, Rect, check_cancel,
    placement::{GUTTER, MARGIN, Placement},
    relationships,
    routing::{Router, Trunk, bundles, route_area_trunks},
    topology::{Area, Topology},
};
use anyhow::Result;
use std::{
    collections::{BTreeMap, HashMap},
    sync::{Arc, atomic::AtomicBool},
};

#[path = "trace/obstacles.rs"]
mod obstacles;
#[path = "trace/repack.rs"]
mod repack;
#[path = "trace/routes.rs"]
mod routes;

#[cfg(test)]
#[path = "trace/tests.rs"]
mod tests;

#[derive(Clone, Debug)]
pub(crate) struct Input {
    topology: Topology,
    layout: LayoutKind,
    classes: HashMap<String, usize>,
    cards: Vec<Rect>,
    areas: Vec<Rect>,
    relationships: Arc<relationships::Index>,
    bundles: Vec<BundleGeometry>,
    trunks: Vec<Trunk>,
    size: [f32; 2],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BoxGeometry {
    pub(crate) position: [f32; 2],
    pub(crate) size: [f32; 2],
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct BundleGeometry {
    pub(crate) points: Vec<[f32; 2]>,
    pub(crate) label: [f32; 2],
}

#[derive(Clone, Debug)]
pub(crate) struct GeometryOverrides {
    pub(crate) cards: BTreeMap<usize, [f32; 2]>,
    pub(crate) boxes: BTreeMap<usize, BoxGeometry>,
    pub(crate) edges: BTreeMap<usize, Vec<[f32; 2]>>,
    pub(crate) bundles: BTreeMap<usize, BundleGeometry>,
    pub(crate) size: [f32; 2],
}

impl Input {
    pub(super) fn new(
        view: &GraphView,
        topology: &Topology,
        placement: &Placement,
        overview: &BoundaryOverview,
    ) -> Self {
        let classes = view
            .nodes
            .iter()
            .enumerate()
            .filter(|&(index, _)| {
                matches!(topology.areas[topology.owners[index]], Area::Boundary(_))
            })
            .map(|(index, node)| (node.key.clone(), index))
            .collect();
        Self {
            topology: topology.clone(),
            layout: placement.layout,
            classes,
            cards: placement.cards.clone(),
            areas: placement.areas.clone(),
            relationships: overview.relationships.clone(),
            bundles: overview.bundles.iter().map(BundleGeometry::from).collect(),
            trunks: placement.trunks.clone(),
            size: placement.size,
        }
    }

    pub(crate) fn class_index(&self, selected: &str) -> Option<usize> {
        self.classes.get(selected).copied()
    }

    pub(crate) fn trace(
        &self,
        selected: &str,
        cancel: &AtomicBool,
    ) -> Result<Option<GeometryOverrides>> {
        check_cancel(cancel)?;
        let Some(index) = self.class_index(selected) else {
            return Ok(None);
        };
        let owner = self.topology.owners[index];
        let related = self.related(index);
        if related.is_empty() {
            return Ok(None);
        }
        let members = &self.topology.members[owner];
        let mut cards = self.cards.clone();
        let mut areas = self.areas.clone();
        repack::Repack {
            members,
            selected: index,
            related: &related,
            area: areas[owner],
            member_header: self.layout.member_header(),
        }
        .apply(&mut cards, cancel)?;
        let packed = bounds_for(areas[owner], members.iter().map(|&index| cards[index]));
        let shift = (MARGIN - packed.origin[0]).max(0.0);
        areas[owner] = translated(packed, [shift, 0.0]);
        move_cards(&mut cards, members, [shift, 0.0]);
        if !same_rect(areas[owner], self.areas[owner]) {
            let moved = obstacles::make_room(&mut areas, owner, cancel)?;
            for (area, shift) in moved {
                move_cards(&mut cards, &self.topology.members[area], shift);
            }
        }
        self.overrides(
            Effective { cards, areas },
            Selection { index, owner },
            cancel,
        )
        .map(Some)
    }

    fn related(&self, selected: usize) -> BTreeMap<usize, Relationship> {
        let mut related = BTreeMap::<usize, Relationship>::new();
        for &edge in self.relationships.incident(selected) {
            let [from, to] = self.relationships.endpoints()[edge];
            if from == to || self.topology.owners[from] != self.topology.owners[to] {
                continue;
            }
            if from == selected {
                related.entry(to).or_default().outgoing = true;
            } else {
                related.entry(from).or_default().incoming = true;
            }
        }
        related
    }

    fn overrides(
        &self,
        effective: Effective,
        selected: Selection,
        cancel: &AtomicBool,
    ) -> Result<GeometryOverrides> {
        let Effective { cards, areas } = effective;
        let moved = position_changes(&self.cards, &cards);
        let boxes = self
            .areas
            .iter()
            .zip(&areas)
            .zip(&self.topology.areas)
            .filter_map(|((&base, &area), kind)| match kind {
                Area::Boundary(index) if !same_rect(base, area) => {
                    Some((*index, BoxGeometry::from(area)))
                }
                _ => None,
            })
            .collect();
        let repacked = self
            .areas
            .iter()
            .zip(&areas)
            .any(|(&base, &area)| !same_rect(base, area));
        let replaced_trunks = repacked
            .then(|| route_area_trunks(&self.topology, &areas, self.layout, cancel))
            .transpose()?;
        let router = Router::from_trunks(
            &self.topology,
            &cards,
            replaced_trunks.as_deref().unwrap_or(&self.trunks),
            self.layout,
        );
        let bundles = replaced_trunks
            .as_deref()
            .map_or_else(BTreeMap::new, |trunks| {
                bundle_changes(bundles(&self.topology, trunks), &self.bundles)
            });
        let edges = routes::EdgeGeometry {
            cards: &cards,
            moved: &moved,
            bundles: &bundles,
            selected,
            router: &router,
        }
        .updates(self, cancel)?;
        let size = active_extent(self.size, &areas, &edges, &bundles);
        Ok(GeometryOverrides {
            cards: moved,
            boxes,
            edges,
            bundles,
            size,
        })
    }
}

struct Effective {
    cards: Vec<Rect>,
    areas: Vec<Rect>,
}

#[derive(Clone, Copy, Default)]
struct Relationship {
    incoming: bool,
    outgoing: bool,
}

#[derive(Clone, Copy)]
struct Selection {
    index: usize,
    owner: usize,
}

fn bounds_for(base: Rect, cards: impl Iterator<Item = Rect>) -> Rect {
    let mut growth = [0.0_f32; 3];
    for card in cards {
        growth[0] = growth[0].max(base.origin[0] - (card.origin[0] - GUTTER));
        growth[1] = growth[1].max(card.end(0) + GUTTER - base.end(0));
        growth[2] = growth[2].max(card.end(1) + GUTTER - base.end(1));
    }
    // World-space conversion can change the clearance by a rounding step.
    let tolerance = f32::EPSILON * base.end(0).abs().max(base.end(1).abs()) * 4.0;
    let [left, right, bottom] = growth.map(|amount| if amount > tolerance { amount } else { 0.0 });
    Rect {
        origin: [base.origin[0] - left, base.origin[1]],
        size: [base.size[0] + left + right, base.size[1] + bottom],
    }
}

fn translated(rect: Rect, shift: [f32; 2]) -> Rect {
    Rect {
        origin: [rect.origin[0] + shift[0], rect.origin[1] + shift[1]],
        size: rect.size,
    }
}

fn move_cards(cards: &mut [Rect], members: &[usize], shift: [f32; 2]) {
    for &index in members {
        cards[index] = translated(cards[index], shift);
    }
}

fn same_rect(left: Rect, right: Rect) -> bool {
    left.origin == right.origin && left.size == right.size
}

fn position_changes(base: &[Rect], cards: &[Rect]) -> BTreeMap<usize, [f32; 2]> {
    base.iter()
        .zip(cards)
        .enumerate()
        .filter(|&(_, (base, rect))| base.origin != rect.origin)
        .map(|(index, (_, rect))| (index, rect.origin))
        .collect()
}

fn bundle_changes(
    bundles: Vec<Bundle>,
    base: &[BundleGeometry],
) -> BTreeMap<usize, BundleGeometry> {
    bundles
        .into_iter()
        .enumerate()
        .filter_map(|(index, bundle)| {
            let geometry = BundleGeometry {
                points: bundle.points,
                label: bundle.label,
            };
            (base.get(index) != Some(&geometry)).then_some((index, geometry))
        })
        .collect()
}

fn extent(areas: &[Rect]) -> [f32; 2] {
    std::array::from_fn(|axis| {
        areas
            .iter()
            .map(|rect| rect.end(axis) + MARGIN)
            .fold([400.0, 300.0][axis], f32::max)
    })
}

fn active_extent(
    base: [f32; 2],
    areas: &[Rect],
    edges: &BTreeMap<usize, Vec<[f32; 2]>>,
    bundles: &BTreeMap<usize, BundleGeometry>,
) -> [f32; 2] {
    let mut result = extent(areas);
    for axis in 0..2 {
        result[axis] = result[axis].max(base[axis]);
    }
    for point in edges
        .values()
        .flatten()
        .chain(bundles.values().flat_map(|bundle| &bundle.points))
    {
        for axis in 0..2 {
            result[axis] = result[axis].max(point[axis] + MARGIN / 2.0);
        }
    }
    result
}

impl From<Rect> for BoxGeometry {
    fn from(rect: Rect) -> Self {
        Self {
            position: rect.origin,
            size: rect.size,
        }
    }
}

impl From<&Bundle> for BundleGeometry {
    fn from(bundle: &Bundle) -> Self {
        Self {
            points: bundle.points.clone(),
            label: bundle.label,
        }
    }
}
