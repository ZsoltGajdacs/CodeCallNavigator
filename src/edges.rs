//! Paint Graphviz's reported geometry through Rune; no layout or call inference.
use crate::theme;
use crate::{app::State, graph_emphasis::GraphEmphasis, projection::ViewEdge};
use codecallnavigator::model::{RelationshipClassification, RelationshipKind, TargetResolution};
use rune::{Color, Shape};
use rune_kit::Kit;

#[path = "edges/boundary_bundles.rs"]
mod boundary_bundles;
#[path = "edges/cache.rs"]
mod cache;
#[path = "edges/display.rs"]
mod display;
#[path = "edges/geometry.rs"]
mod geometry;
#[path = "edges/route.rs"]
mod prepared;
#[path = "edges/viewport.rs"]
mod viewport;

pub(crate) use boundary_bundles::BundleKind;
pub use cache::GeometryCache;
pub(crate) use cache::RouteSlot as OverviewRoute;
use display::VisibleRoutes;
use prepared::{Paint, Route};
use viewport::Viewport;

#[derive(Clone, Copy)]
struct Style {
    color: Color,
    width: f32,
    dashed: bool,
}

pub fn render(state: &State, k: &Kit, emphasis: &GraphEmphasis) -> Shape {
    let routes = VisibleRoutes::new(state, emphasis);
    let paint = routes.paint();
    let outgoing = if routes.compact() {
        Shape::new()
    } else {
        paint_outgoing_routes(state, paint, k)
    };
    routes.fold(outgoing, |shape, display, route| {
        route.paint(shape, paint, routes.style(display, k))
    })
}

pub(crate) fn overview_route_at(
    state: &State,
    emphasis: &GraphEmphasis,
    point: [f32; 2],
) -> Option<OverviewRoute> {
    state.graph_view.boundary_overview.as_ref()?;
    if !point
        .iter()
        .zip(state.viewport)
        .all(|(p, end)| (0.0..=end).contains(p))
    {
        return None;
    }
    const HIT_RADIUS: f32 = 6.0;
    let routes = VisibleRoutes::new(state, emphasis);
    let pan = routes.paint().pan;
    // Fold in paint order so a tie at a crossing picks the stroke on top.
    routes
        .fold(None, |nearest, display, route| {
            let limit = nearest.map_or(HIT_RADIUS * HIT_RADIUS, |(_, distance)| distance);
            route
                .distance_squared(point, pan, limit)
                .map(|distance| (display.slot(), distance))
                .or(nearest)
        })
        .map(|(slot, _)| slot)
}

fn paint_outgoing_routes(state: &State, paint: Paint, k: &Kit) -> Shape {
    state
        .graph_motion
        .outgoing_routes()
        .fold(Shape::new(), |shape, (edge, opacity)| {
            Route::new(&edge.points, state.nav.camera.zoom).paint(
                shape,
                paint,
                style(edge, k, opacity),
            )
        })
}

pub(crate) fn render_preview(
    view: &crate::projection::GraphView,
    camera: &crate::camera::Camera,
    size: [f32; 2],
    k: &Kit,
) -> Shape {
    let viewport = Viewport::new(size);
    view.edges.iter().fold(Shape::new(), |shape, edge| {
        Route::new(&edge.points, camera.zoom).paint(
            shape,
            Paint {
                pan: camera.pan,
                viewport,
                detail_scale: 1.0,
            },
            style(edge, k, 1.0),
        )
    })
}

fn style(edge: &ViewEdge, k: &Kit, opacity: f32) -> Style {
    let (color, dashed) = appearance(edge.classification, k);
    Style {
        color: color.alpha(color.a * opacity),
        width: (1.2 + (edge.count as f32).ln_1p() * 0.12).min(2.4),
        dashed,
    }
}

pub(crate) fn appearance(classification: RelationshipClassification, k: &Kit) -> (Color, bool) {
    let reference = classification.kind == RelationshipKind::FunctionReference;
    let direct = direct_call(classification);
    let color = if reference {
        theme::callback(k)
    } else if direct {
        k.c.text_muted.alpha(0.7)
    } else {
        theme::uncertain(k)
    };
    (color, !direct)
}

fn direct_call(classification: RelationshipClassification) -> bool {
    classification.kind == RelationshipKind::Call
        && classification.resolution == TargetResolution::Direct
}

pub(crate) fn visible(points: &[[f32; 2]], viewport: [f32; 2]) -> bool {
    if points.len() < 2 {
        return false;
    }
    Viewport::new(viewport).intersects(geometry::bounds(points), [0.0; 2])
}

fn stroke(shape: Shape, control_points: &[[f32; 2]], style: Style) -> Shape {
    Route::new(control_points, 1.0).paint(
        shape,
        Paint {
            pan: [0.0, 0.0],
            viewport: Viewport::unbounded(),
            detail_scale: 1.0,
        },
        style,
    )
}

#[cfg(test)]
fn spline_points(points: &[[f32; 2]]) -> Vec<[f32; 2]> {
    geometry::flatten(points)
}

fn arrow(shape: Shape, (tip, angle): ([f32; 2], f32), color: Color, scale: f32) -> Shape {
    let length = 7.0 * scale;
    let width = 3.0 * scale;
    let rear = [tip[0] - length * angle.cos(), tip[1] - length * angle.sin()];
    shape.fill(
        vec![
            tip,
            [rear[0] + width * angle.sin(), rear[1] - width * angle.cos()],
            [rear[0] - width * angle.sin(), rear[1] + width * angle.cos()],
        ],
        color,
    )
}

/// Draw an already-laid-out connector using the shared spline and arrow renderer.
pub fn route(shape: Shape, points: &[[f32; 2]], color: Color, dashed: bool) -> Shape {
    if points.len() < 2 {
        return shape;
    }
    stroke(
        shape,
        points,
        Style {
            color,
            width: 1.5,
            dashed,
        },
    )
}

#[cfg(test)]
#[path = "edges/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "edges/viewport_tests.rs"]
mod viewport_tests;
