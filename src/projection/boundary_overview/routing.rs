//! Four-sided crossing trunks and their original semantic edge leads.
#[path = "routing_local.rs"]
mod local;
#[path = "routing_map.rs"]
pub(super) mod map;
#[path = "routing_paths.rs"]
mod paths;
#[path = "routing_ports.rs"]
mod positioned_ports;
#[cfg(test)]
#[path = "routing_prototype.rs"]
pub(super) mod prototype;
#[path = "routing_rank.rs"]
mod ranking;
#[path = "routing_refine.rs"]
mod refinement;
pub(super) use refinement::routes as refine_routes;
#[path = "routing_score.rs"]
mod score;

use super::{
    Bundle, GraphView, LayoutKind, Rect, check_cancel,
    placement::Placement,
    topology::{Area, Topology},
};
use anyhow::Result;
use paths::{ExteriorTracks, Obstacles, RoutePorts};
use ranking::{Nearby, RouteRank};
use std::sync::atomic::AtomicBool;

pub(super) use score::Score;
pub(super) use {local::LocalRouter, paths::Port};

type Point = [f32; 2];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Side {
    Left,
    Right,
    Top,
    Bottom,
}

impl Side {
    const ALL: [Self; 4] = [Self::Right, Self::Left, Self::Bottom, Self::Top];

    fn index(self) -> usize {
        match self {
            Self::Right => 0,
            Self::Left => 1,
            Self::Bottom => 2,
            Self::Top => 3,
        }
    }

    fn axis(self) -> usize {
        usize::from(matches!(self, Self::Top | Self::Bottom))
    }

    fn coordinate(self, rect: Rect) -> f32 {
        let axis = self.axis();
        if self.sign() < 0.0 {
            rect.origin[axis]
        } else {
            rect.end(axis)
        }
    }

    fn sign(self) -> f32 {
        match self {
            Self::Left | Self::Top => -1.0,
            Self::Right | Self::Bottom => 1.0,
        }
    }

    fn preferred_pair(layout: LayoutKind, source: Rect, target: Rect) -> [Self; 2] {
        if layout.prefers_vertical_ports() {
            if source.end(1) <= target.origin[1] {
                return [Self::Bottom, Self::Top];
            }
            if target.end(1) <= source.origin[1] {
                return [Self::Top, Self::Bottom];
            }
        }
        Self::horizontal_pair(source, target)
    }

    fn horizontal_pair(source: Rect, target: Rect) -> [Self; 2] {
        if source.middle(0) <= target.middle(0) {
            [Self::Right, Self::Left]
        } else {
            [Self::Left, Self::Right]
        }
    }
}

pub(super) fn route(
    view: &mut GraphView,
    topology: &Topology,
    placement: &Placement,
    cancel: &AtomicBool,
) -> Result<Vec<Bundle>> {
    let router = Router::from_trunks(
        topology,
        &placement.cards,
        &placement.trunks,
        placement.layout,
    );
    for (index, edge) in view.edges.iter_mut().enumerate() {
        check_cancel(cancel)?;
        edge.points = router.edge(index, [edge.from, edge.to], cancel)?;
    }
    Ok(bundles(topology, &placement.trunks))
}

pub(super) fn bundles(topology: &Topology, trunks: &[Trunk]) -> Vec<Bundle> {
    trunks
        .iter()
        .zip(&topology.crossings)
        .map(|(trunk, crossing)| Bundle {
            edges: crossing.edges.clone(),
            label: trunk.label(),
            points: cubic(trunk.vertices.iter().copied()),
        })
        .collect()
}

pub(super) struct Router<'a> {
    topology: &'a Topology,
    cards: &'a [Rect],
    locals: Vec<Option<LocalRouter>>,
    layout: LayoutKind,
    trunks: &'a [Trunk],
}

impl<'a> Router<'a> {
    pub(super) fn from_trunks(
        topology: &'a Topology,
        cards: &'a [Rect],
        trunks: &'a [Trunk],
        layout: LayoutKind,
    ) -> Self {
        Self {
            topology,
            cards,
            locals: member_routers(topology, cards),
            layout,
            trunks,
        }
    }

    pub(super) fn local(&self, owner: usize) -> Option<&LocalRouter> {
        self.locals[owner].as_ref()
    }

    pub(super) fn edge(
        &self,
        index: usize,
        endpoints: [usize; 2],
        cancel: &AtomicBool,
    ) -> Result<Vec<Point>> {
        let [from, to] = endpoints.map(|index| self.cards[index]);
        let [source, target] = endpoints.map(|index| self.topology.owners[index]);
        let Some(bundle) = self.topology.edge_crossings[index] else {
            return self.local(source).map_or_else(
                || LocalRouter::new(&[from]).between([from, to], self.layout, cancel),
                |local| local.between([from, to], self.layout, cancel),
            );
        };
        let trunk = &self.trunks[bundle];
        let start = trunk.vertices[0];
        let end = trunk.vertices[trunk.vertices.len() - 1];
        let from = lead(
            self.local(source),
            from,
            Port::inward(trunk.sides[0], start),
            cancel,
        )?;
        let to = lead(
            self.local(target),
            to,
            Port::inward(trunk.sides[1], end),
            cancel,
        )?;
        Ok(cubic(
            from.into_iter()
                .chain(trunk.vertices.iter().copied())
                .chain(to.into_iter().rev()),
        ))
    }
}

fn member_routers(topology: &Topology, cards: &[Rect]) -> Vec<Option<LocalRouter>> {
    topology
        .areas
        .iter()
        .zip(&topology.members)
        .map(|(area, members)| {
            if matches!(area, Area::Class(_)) {
                return None;
            }
            let obstacles: Vec<_> = members.iter().map(|&index| cards[index]).collect();
            Some(LocalRouter::new(&obstacles))
        })
        .collect()
}

pub(super) fn route_area_trunks(
    topology: &Topology,
    areas: &[Rect],
    layout: LayoutKind,
    cancel: &AtomicBool,
) -> Result<Vec<Trunk>> {
    let mut trunks = Vec::new();
    let mut nearby = Nearby::default();
    let obstacles = Obstacles::new(areas);
    let ports = positioned_ports::locate(topology, areas);
    let mut exterior = ExteriorTracks::default();
    for (crossing, ports) in topology.crossings.iter().zip(ports) {
        check_cancel(cancel)?;
        let rank = RouteRank {
            crossing,
            crossings: &topology.crossings,
            trunks: &trunks,
            nearby: &nearby,
            ignore: None,
        };
        let sides = Side::preferred_pair(layout, areas[crossing.from], areas[crossing.to]);
        let preferred = [ports.port(false, sides[0]), ports.port(true, sides[1])];
        let trunk = obstacles.quick(
            RoutePorts {
                preferred,
                choices: [ports.exit, ports.entry],
                exterior: &mut exterior,
            },
            |trunk| rank.quality(trunk),
            cancel,
        )?;
        nearby.insert(&trunk);
        trunks.push(trunk);
    }
    Ok(trunks)
}

pub(super) fn score_trunks(trunks: &[Trunk], topology: &Topology) -> Option<Score> {
    score::routes(trunks, &topology.crossings)
}

#[derive(Clone, Debug)]
pub(super) struct Trunk {
    pub(super) vertices: Vec<Point>,
    pub(super) sides: [Side; 2],
}

impl Trunk {
    fn label(&self) -> Point {
        let [a, b] = [self.vertices[0], self.vertices[1]];
        let ratio = (18.0 / score::distance(a, b)).min(0.75);
        std::array::from_fn(|axis| a[axis] + (b[axis] - a[axis]) * ratio)
    }
}

fn lead(
    router: Option<&LocalRouter>,
    card: Rect,
    portal: Port,
    cancel: &AtomicBool,
) -> Result<Vec<Point>> {
    router.map_or_else(
        || Ok(vec![portal.point]),
        |router| router.vertices(Port::new(portal.side, card, 0.5), portal, cancel),
    )
}

// The shared renderer consumes a start point followed by cubic control triples.
pub(super) fn cubic(points: impl IntoIterator<Item = [f32; 2]>) -> Vec<[f32; 2]> {
    let mut result = Vec::new();
    for point in points {
        if let Some(&start) = result.last() {
            if start != point {
                result.extend([start, point, point]);
            }
        } else {
            result.push(point);
        }
    }
    result
}
