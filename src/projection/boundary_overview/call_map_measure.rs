//! Compare baseline and candidate paths at the detail capture's screen tolerance.
use crate::projection::boundary_overview::{
    GraphView, Rect,
    map_geometry::{Point, length, parallel_overlap, proper_crossing, segment_hits_rect},
    topology::Topology,
};
use crate::projection::route_geometry::flatten;
use serde_json::{Value, json};

pub(crate) fn measure(view: &GraphView, zoom: f32) -> Value {
    let topology = Topology::new(view);
    let overview = view.boundary_overview.as_ref().unwrap();
    let areas = topology
        .areas
        .iter()
        .map(|area| {
            let (origin, size) = area.rect(view);
            Rect {
                origin: origin.map(|x| x * zoom),
                size: size.map(|x| x * zoom),
            }
        })
        .collect::<Vec<_>>();
    let paths = overview
        .bundles
        .iter()
        .map(|bundle| flat_path(&bundle.points, zoom))
        .collect::<Vec<_>>();
    let (crossings, overlap) = contacts(&paths);
    let through_cards = paths
        .iter()
        .zip(&topology.crossings)
        .filter(|(path, route)| {
            areas.iter().enumerate().any(|(index, &area)| {
                ![route.from, route.to].contains(&index)
                    && path
                        .windows(2)
                        .any(|pair| segment_hits_rect(pair[0], pair[1], area))
            })
        })
        .count();
    let mut lengths = paths
        .iter()
        .map(|route| {
            route
                .windows(2)
                .map(|pair| length(pair[0], pair[1]))
                .sum::<f32>()
                / zoom
        })
        .collect::<Vec<_>>();
    lengths.sort_unstable_by(f32::total_cmp);
    let straight = paths.iter().filter(|path| path.len() == 2).count();
    json!({
        "endpoint_count": areas.len(),
        "directed_route_count": paths.len(),
        "proper_crossings": crossings,
        "near_parallel_overlap_screen_px": overlap,
        "routes_through_unrelated_cards": through_cards,
        "straight_routes": straight,
        "median_route_length": lengths.get(lengths.len() / 2),
        "total_route_length": lengths.iter().sum::<f32>(),
        "measurement_zoom": zoom,
    })
}

fn flat_path(points: &[Point], zoom: f32) -> Vec<Point> {
    let scaled = points
        .iter()
        .map(|p| p.map(|x| x * zoom))
        .collect::<Vec<_>>();
    let mut path = Vec::new();
    for point in flatten(&scaled) {
        let count = path.len();
        if count >= 2
            && crate::projection::route_geometry::distance_squared(
                path[count - 1],
                [path[count - 2], point],
            ) <= 0.0001
        {
            path.pop();
        }
        if path.last() != Some(&point) {
            path.push(point);
        }
    }
    path
}

fn contacts(paths: &[Vec<Point>]) -> (usize, f32) {
    let segments = paths
        .iter()
        .enumerate()
        .flat_map(|(route, path)| path.windows(2).map(move |pair| (route, [pair[0], pair[1]])))
        .collect::<Vec<_>>();
    let mut crossings = 0;
    let mut overlap = 0.0;
    for (index, &(route, [a, b])) in segments.iter().enumerate() {
        for &(other, [c, d]) in &segments[(index + 1)..] {
            if route == other || apart([a, b], [c, d]) {
                continue;
            }
            crossings += usize::from(proper_crossing(a, b, c, d));
            overlap += parallel_overlap([a, b], [c, d], 2.0);
        }
    }
    (crossings, overlap)
}

fn apart([a, b]: [Point; 2], [c, d]: [Point; 2]) -> bool {
    (0..2).any(|axis| {
        a[axis].min(b[axis]) > c[axis].max(d[axis]) + 2.0
            || c[axis].min(d[axis]) > a[axis].max(b[axis]) + 2.0
    })
}
