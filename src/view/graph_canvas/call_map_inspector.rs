//! Details for the selected standalone class or directed Call map route.
use super::class_count;
use crate::{
    app::State,
    boundary_selection::MapSelection,
    projection::boundary_overview::{
        MapEndpoint,
        call_map::{ClassLink, Map},
    },
    theme,
};
use rune::{Cursor, El, ScrollSpec, col, row, text};
use rune_kit::{Button, ControlSize, Kit, ScrollBar};

pub(super) fn render(state: &State, k: &Kit, map: &Map) -> Option<El> {
    let (title, detail) = selection_detail(state, k, map, state.map_selection()?);
    let width = (state.viewport[0] * 0.32).clamp(220.0, 380.0);
    Some(
        theme::floating_surface(k)
            .key("call-map-inspector")
            .pin(
                None,
                Some(12.0),
                Some(12.0),
                Some(state.ui.canvas_bottom_inset + 12.0),
            )
            .w(width)
            .padding(12.0)
            .gap(10.0)
            .child(
                row()
                    .gap(8.0)
                    .center_y()
                    .child(
                        text(title)
                            .font(k.ty.body_medium)
                            .color(k.c.text_base)
                            .wrap()
                            .grow(1.0),
                    )
                    .child(
                        Button::new("Close")
                            .control_size(ControlSize::Small)
                            .on_press(|state: &mut State| {
                                state.clear_boundary_trace();
                            })
                            .build(k),
                    ),
            )
            .child(
                col()
                    .key("call-map-inspector-links")
                    .grow(1.0)
                    .min_h(0.0)
                    .scroll(ScrollSpec::default())
                    .scroll_bars_xy(k)
                    .child(detail),
            ),
    )
}

fn selection_detail(state: &State, k: &Kit, map: &Map, selection: MapSelection) -> (String, El) {
    let view = &state.graph_view;
    match selection {
        MapSelection::Route(index) => {
            let route = &map.routes[index];
            let [from, to] = route.endpoints.map(|endpoint| endpoint.name(view));
            let count = class_count(route.class_pairs.len(), "class link", "class links");
            (
                format!("{from} → {to}"),
                col()
                    .gap(6.0)
                    .child(text(count).font(k.ty.small).color(k.c.text_muted))
                    .children(
                        route
                            .class_pairs
                            .iter()
                            .map(|&pair| class_pair(state, k, pair)),
                    ),
            )
        }
        MapSelection::Class(index) => (
            view.nodes[index].label.clone(),
            col()
                .gap(12.0)
                .child(
                    text("Standalone class")
                        .font(k.ty.small)
                        .color(k.c.text_muted),
                )
                .child(class_links(state, k, index, Direction::Incoming))
                .child(class_links(state, k, index, Direction::Outgoing)),
        ),
    }
}

enum Direction {
    Incoming,
    Outgoing,
}

fn class_links(state: &State, k: &Kit, node: usize, direction: Direction) -> El {
    let map = state.graph_view.call_map().expect("Call map inspector");
    let (title, end) = match direction {
        Direction::Incoming => ("Incoming links", 1),
        Direction::Outgoing => ("Outgoing links", 0),
    };
    let mut links = map
        .routes
        .iter()
        .filter(|route| route.endpoints[end] == MapEndpoint::Class(node))
        .flat_map(|route| route.class_pairs.iter().copied())
        .peekable();
    let content = col()
        .gap(5.0)
        .child(text(title).font(k.ty.ui_medium).color(k.c.text_base));
    if links.peek().is_none() {
        content.child(text("None").font(k.ty.small).color(k.c.text_muted))
    } else {
        content.children(links.map(|link| source_label(state, k, link, 1 - end)))
    }
}

fn class_pair(state: &State, k: &Kit, link: ClassLink) -> El {
    row()
        .gap(8.0)
        .center_y()
        .child(source_label(state, k, link, 0).grow(1.0).min_w(0.0))
        .child(text("→").font(k.ty.small).color(k.c.text_muted))
        .child(source_label(state, k, link, 1).grow(1.0).min_w(0.0))
}

fn source_label(state: &State, k: &Kit, link: ClassLink, end: usize) -> El {
    let node = &state.graph_view.nodes[link.classes[end]];
    let label = text(&node.label)
        .font(theme::mono(12.0, 500.0))
        .color(k.c.text_base)
        .wrap()
        .help(&node.description);
    let edge = link
        .snapshot_edge
        .and_then(|index| state.graph.as_ref()?.data.edges.get(index as usize));
    if let Some(edge) = edge {
        let method = [edge.from, edge.to][end];
        k.interactive(label)
            .role("button")
            .focusable(true)
            .cursor(Cursor::Pointer)
            .label(format!("Open a linked method in {}", node.label))
            .on_press(move |state: &mut State| state.focus_graph_method(method))
    } else {
        label
    }
}
