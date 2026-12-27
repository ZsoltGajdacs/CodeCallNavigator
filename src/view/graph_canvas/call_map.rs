//! Native endpoint cards, route counts, and selection inspection for the Call map.
use crate::{
    app::State,
    boundary_selection::MapSelection,
    graph_emphasis::GraphEmphasis,
    projection::boundary_overview::{MapEndpoint, call_map::Map},
    theme,
};
use rune::{Cursor, El, TextStyle, canvas, col, el, row, text};
use rune_kit::Kit;

#[path = "call_map_inspector.rs"]
mod inspector;

pub(super) fn render(state: &State, k: &Kit, map: &Map) -> El {
    let emphasis = state.canvas_emphasis();
    let view = &state.graph_view;
    let camera = &state.nav.camera;
    let nodes = map.endpoints.iter().filter_map(|&endpoint| {
        let (position, size) = endpoint.rect(view);
        camera
            .shows_box(position, size, state.viewport)
            .then(|| node(state, k, endpoint, &emphasis))
    });
    let counts = (0..map.routes.len()).filter_map(|index| count(state, k, index, &emphasis));
    let content = el()
        .key("call-map")
        .motion(rune::Spring::NONE)
        .w_full()
        .h_full()
        .child(
            canvas(crate::edges::render(state, k, &emphasis))
                .w_full()
                .h_full()
                .inert(),
        )
        .children(nodes)
        .children(counts)
        .child(legend(k, state.ui.canvas_bottom_inset))
        .children(inspector::render(state, k, map));
    if state.view_is_current() {
        content
    } else {
        content.inert().opacity(0.45)
    }
}

fn node(state: &State, k: &Kit, endpoint: MapEndpoint, emphasis: &GraphEmphasis) -> El {
    let view = &state.graph_view;
    let camera = &state.nav.camera;
    let zoom = camera.zoom;
    let (position, size) = endpoint.rect(view);
    let [x, y] = camera.screen(position);
    let name = endpoint.name(view);
    let frame = col()
        .absolute(x, y)
        .size(size[0] * zoom, size[1] * zoom)
        .justify_center()
        .padding(12.0 * zoom)
        .radius((8.0 * zoom).clamp(2.0, 9.0))
        .cursor(Cursor::Pointer)
        .role("button")
        .focusable(true);
    match endpoint {
        MapEndpoint::Boundary(index) => boundary_node(frame, state, k, index),
        MapEndpoint::Class(index) => {
            let class = &view.nodes[index];
            let selected = state.map_selection() == Some(MapSelection::Class(index));
            let outline = theme::boundary_connector(k);
            k.interactive(
                frame
                    .key(format!("call-map-class-{}", class.key))
                    .border(if selected { 2.0 } else { 1.0 }, outline)
                    .fill(theme::card_surface(k, selected, false))
                    .label(format!("Inspect standalone class {name}"))
                    .help(&class.description)
                    .children((size[1] * zoom >= 10.0).then(|| node_title(k, name, zoom, 16.0))),
            )
            .opacity(emphasis.card_opacity(index))
            .on_press(move |state: &mut State| state.select_map(MapSelection::Class(index)))
        }
    }
}

fn boundary_node(frame: El, state: &State, k: &Kit, index: usize) -> El {
    let view = &state.graph_view;
    let zoom = state.nav.camera.zoom;
    let name = MapEndpoint::Boundary(index).name(view);
    let height = view.boundary_boxes[index].size[1];
    let group = &view.boundary_boxes[index];
    let colors = theme::BoundaryBoxColors::overview(k);
    let caption = class_count(group.members.len(), "class", "classes");
    let frame = frame
        .children((height * zoom >= 8.0).then(|| node_title(k, name, zoom, 18.0)))
        .children((zoom >= 0.48).then(|| {
            text(&caption)
                .font(TextStyle::new(13.0 * zoom, 400.0))
                .color(k.c.text_muted)
        }));
    k.interactive(
        frame
            .key(format!("call-map-boundary-{}", group.key))
            .border(1.0, colors.outline)
            .fill(colors.fill)
            .label(format!("Open {name}, {caption}"))
            .help(name),
    )
    .on_press(move |state: &mut State| state.open_map_boundary(index))
}

fn node_title(k: &Kit, name: &str, zoom: f32, size: f32) -> El {
    text(name)
        .font(TextStyle::new((size * zoom).max(8.0), 600.0))
        .color(k.c.text_base)
        .truncate()
}

fn count(state: &State, k: &Kit, index: usize, emphasis: &GraphEmphasis) -> Option<El> {
    let camera = &state.nav.camera;
    let view = &state.graph_view;
    let map = view.call_map()?;
    let route = &map.routes[index];
    let selected = state.map_selection() == Some(MapSelection::Route(index));
    let detail_zoom = if route.class_pairs.len() == 1 {
        0.95
    } else {
        0.45
    };
    if camera.zoom < detail_zoom && !selected {
        return None;
    }
    let bundle = &view.boundary_overview.as_ref()?.bundles[index];
    let pairs = route.class_pairs.len();
    let kind = crate::edges::BundleKind::of(bundle, &view.edges);
    let (caption, certainty) = match kind {
        crate::edges::BundleKind::Direct => (pairs.to_string(), ""),
        crate::edges::BundleKind::Mixed => (format!("{pairs} ?"), ", includes other relationships"),
        crate::edges::BundleKind::Uncertain => (
            format!("{pairs} ?"),
            ", uncertain targets or other relationships",
        ),
    };
    let scale = camera.zoom.clamp(0.6, 1.3);
    let size = [(caption.len() as f32 * 8.0 + 14.0) * scale, 21.0 * scale];
    let world_size = size.map(|length| length / camera.zoom);
    let origin = std::array::from_fn(|axis| bundle.label[axis] - world_size[axis] / 2.0);
    if !camera.shows_box(origin, world_size, state.viewport)
        || map.overlaps_endpoint(view, origin, world_size)
    {
        return None;
    }
    let [x, y] = camera.screen(origin);
    let [from, to] = route.endpoints.map(|endpoint| endpoint.name(view));
    let ink = kind.color(k);
    let relevant = bundle
        .edges
        .iter()
        .any(|&edge| emphasis.edge_emphasized(edge));
    Some(
        k.interactive(
            el().key(format!("call-map-route-{index}"))
                .absolute(x, y)
                .size(size[0], size[1])
                .center()
                .radius(5.0)
                .border(1.0, ink.alpha(0.65))
                .fill(theme::card_surface(k, selected, false))
                .child(
                    text(&caption)
                        .font(theme::mono(11.0 * scale, 600.0))
                        .color(ink)
                        .inert(),
                ),
        )
        .role("button")
        .opacity(if relevant { 1.0 } else { 0.4 })
        .focusable(true)
        .cursor(Cursor::Pointer)
        .label(format!(
            "Inspect {from} to {to}, {pairs} class links{certainty}"
        ))
        .on_press(move |state: &mut State| state.select_map(MapSelection::Route(index))),
    )
}

fn class_count(count: usize, singular: &str, plural: &str) -> String {
    format!("{count} {}", if count == 1 { singular } else { plural })
}

fn legend(k: &Kit, footer: f32) -> El {
    let marker = |color| el().size(16.0, 10.0).radius(3.0).border(1.0, color);
    row()
        .key("call-map-legend")
        .pin(Some(12.0), None, None, Some(footer + 12.0))
        .gap(6.0)
        .center_y()
        .child(marker(theme::BoundaryBoxColors::overview(k).outline))
        .child(text("Boundary").font(k.ty.small).color(k.c.text_muted))
        .child(marker(theme::boundary_connector(k)))
        .child(
            text("Standalone class")
                .font(k.ty.small)
                .color(k.c.text_muted),
        )
        .inert()
}
