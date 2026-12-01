//! One virtual scroll surface for the two graph catalogs.
use super::graph_canvas::{preview_boundary_box, preview_card};
use crate::{
    app::State,
    camera::Camera,
    connection_listing::{
        BOUNDARY_GRAPH_HEIGHT, CARD_GAP, Card, Preview, SCROLL_KEY, Target, boundary_row_height,
    },
    navigation::ViewMode,
    presentation::WithinClassTarget,
    projection::GraphView,
    theme,
};
use rune::{El, GrowthSpec, MagnifyEvent, ScrollSpec, canvas, col, el, row, text};
use rune_kit::{Kit, ScrollBar};

const SIDE_PADDING: f32 = 16.0;

pub(super) fn view(state: &State, k: &Kit, architecture: Option<El>) -> El {
    let overview = &state.connection_listing;
    let width = (state.viewport[0] - 2.0 * SIDE_PADDING).max(1.0);
    let zoom = overview.zoom();
    let kit = k.clone();
    let title = match state.nav.view {
        ViewMode::EntryPoints => format!("{} entry points", overview.cards.len()),
        ViewMode::Boundaries => format!("{} boundaries", overview.cards.len()),
        ViewMode::Project => String::new(),
    };
    let content = if overview.cards.is_empty() {
        col().grow(1.0).center().child(
            text(&overview.message)
                .font(k.ty.ui)
                .color(k.c.text_muted)
                .wrap(),
        )
    } else {
        scroll_cards(state, width, zoom, kit)
    };
    col()
        .key("connection-overview")
        .grow(1.0)
        .min_w(0.0)
        .min_h(0.0)
        .fill(theme::canvas(k))
        .pb(state.ui.canvas_bottom_inset + 8.0)
        .on_layout(|state: &mut State, rect| {
            state.resize_graph_viewport([rect[2], rect[3]]);
            state.source_popup.canvas = [rect[0], rect[1]];
        })
        .children(architecture.map(|panel| row().px(SIDE_PADDING).pt(8.0).child(panel)))
        .child(if overview.cards.is_empty() {
            el()
        } else {
            text(title)
                .font(k.ty.ui_medium)
                .color(k.c.text_base)
                .px(SIDE_PADDING)
                .py(12.0)
        })
        .child(content)
}

fn scroll_cards(state: &State, width: f32, zoom: f32, k: Kit) -> El {
    let scrollbar_kit = k.clone();
    let row_estimate = if state.nav.view == ViewMode::Boundaries {
        boundary_row_height(zoom)
    } else {
        150.0 * zoom + CARD_GAP
    };
    col()
        .key(SCROLL_KEY)
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .scroll_xy()
        .on_scroll_offset(state.connection_listing.observe_scroll())
        .on_magnify(|state: &mut State, event: MagnifyEvent, _| {
            state.connection_listing.magnify(1.0 + event.delta);
            true
        })
        .child(
            col()
                .key("connection-overview-rows")
                .w(width * zoom.max(1.0) + 2.0 * SIDE_PADDING)
                .px(SIDE_PADDING)
                .growth(GrowthSpec::default())
                .virtual_rows_version(state.revision)
                .virtual_rows(
                    state.connection_listing.cards.len(),
                    row_estimate,
                    |state: &State, index| {
                        state.connection_listing.cards[index].key.as_str().into()
                    },
                    move |state: &State, index| {
                        card(
                            &state.connection_listing.cards[index],
                            index,
                            PreviewFrame { width, zoom },
                            &k,
                        )
                    },
                )
                .on_visible_rows(State::set_listing_visible_rows),
        )
        .scroll_bars_xy(&scrollbar_kit)
}

#[derive(Clone, Copy)]
struct PreviewFrame {
    width: f32,
    zoom: f32,
}

fn card(card: &Card, index: usize, frame: PreviewFrame, k: &Kit) -> El {
    let boundary = !matches!(&card.target, Target::Entry(_));
    let graph = match &card.preview {
        Preview::Ready(view) => graph_preview(view, boundary.then_some(index), frame, k),
        Preview::Pending(_) => preview_status("Preparing boundary preview…", frame.zoom, k),
        Preview::Failed(error) => preview_status(
            &format!("Could not draw this boundary. {error}"),
            frame.zoom,
            k,
        ),
    };
    let surface = col()
        .w_full()
        .min_w(0.0)
        .radius(8.0)
        .border(1.0, k.c.border_muted)
        .hover(k.c.text_accent.alpha(0.05));
    let key = format!("open-{}", card.key);
    let surface = match &card.target {
        Target::Entry(symbol) => {
            let name = match &card.preview {
                Preview::Ready(view) => view
                    .nodes
                    .first()
                    .map_or(symbol.as_str(), |node| &node.label),
                _ => symbol,
            };
            let symbol = symbol.clone();
            surface
                .key(key)
                .focusable(true)
                .role("button")
                .label(format!("Open entry point {name}"))
                .on_press(move |state: &mut State| state.focus_entry_point(symbol.clone()))
                .child(graph)
        }
        Target::Architecture { id, label, members } => {
            let id = id.clone();
            surface
                .key(&card.key)
                .h(boundary_row_height(frame.zoom) - CARD_GAP)
                .clip_soft(0.0)
                .child(group_open(
                    GroupCaption {
                        key,
                        label: format!("Open {label}"),
                        members: *members,
                    },
                    k,
                    move |state| {
                        state.focus_architecture_boundary(id.clone());
                    },
                ))
                .child(graph)
        }
        Target::Boundary { gateway, members } => surface
            .key(&card.key)
            .h(boundary_row_height(frame.zoom) - CARD_GAP)
            .clip_soft(0.0)
            .child(boundary_open(key, gateway, *members, k))
            .child(graph),
    };
    let row = col().w_full().pb(CARD_GAP).child(surface);
    if boundary {
        row.h(boundary_row_height(frame.zoom))
    } else {
        row
    }
}

fn boundary_open(
    key: String,
    gateway: &codecallnavigator::search::ClassIdentity,
    members: usize,
    k: &Kit,
) -> El {
    let label = format!("Open {} boundary", gateway.container);
    let gateway = gateway.clone();
    group_open(
        GroupCaption {
            key,
            label,
            members,
        },
        k,
        move |state| state.focus_boundary(gateway.clone()),
    )
}

struct GroupCaption {
    key: String,
    label: String,
    members: usize,
}

fn group_open(caption: GroupCaption, k: &Kit, action: impl Fn(&mut State) + 'static) -> El {
    let GroupCaption {
        key,
        label,
        members,
    } = caption;
    row()
        .key(key)
        .focusable(true)
        .press_on_return()
        .role("button")
        .label(&label)
        .hover(k.c.text_accent.alpha(0.08))
        .gap(8.0)
        .px(12.0)
        .pt(8.0)
        .on_press(action)
        .child(text(label).font(k.ty.small).color(k.c.text_accent))
        .child(
            text(format!("{members} members"))
                .font(k.ty.small)
                .color(k.c.text_muted),
        )
}

fn graph_preview(view: &GraphView, row: Option<usize>, frame: PreviewFrame, k: &Kit) -> El {
    let graph = preview(view, row, frame, k);
    if view.omitted_nodes == 0 && view.omitted_edges == 0 {
        return graph;
    }
    let omitted = format!(
        "Preview omits {} nodes and {} links",
        view.omitted_nodes, view.omitted_edges
    );
    col().child(graph).child(
        text(omitted)
            .font(k.ty.small)
            .color(k.c.text_muted)
            .px(12.0)
            .pb(8.0),
    )
}

fn preview(view: &GraphView, row: Option<usize>, frame: PreviewFrame, k: &Kit) -> El {
    let PreviewFrame { width, zoom } = frame;
    let fit_width = width / view.size[0].max(1.0);
    let boundary = !view.boundary_boxes.is_empty();
    let height = if boundary {
        BOUNDARY_GRAPH_HEIGHT
    } else {
        440.0
    };
    let fit_height = height / view.size[1].max(1.0);
    let scale = fit_width.min(fit_height).min(1.2) * zoom;
    let scaled = [view.size[0] * scale, view.size[1] * scale];
    let graph_height = if boundary { height * zoom } else { scaled[1] };
    let size = [width * zoom.max(1.0), graph_height];
    let mut camera = Camera::default();
    camera.zoom = scale;
    camera.pan = [
        ((size[0] - scaled[0]) / 2.0).max(0.0),
        ((size[1] - scaled[1]) / 2.0).max(0.0),
    ];
    let mut graph = el().size(size[0], size[1]).clip_soft(0.0);
    if let Some(group) = view.boundary_boxes.first() {
        graph = graph.child(preview_boundary_box(group, &camera, k));
    }
    graph = graph.child(
        canvas(crate::edges::render_preview(view, &camera, size, k))
            .size(size[0], size[1])
            .inert(),
    );
    for (index, node) in view.nodes.iter().enumerate() {
        let target = row.map(|row| WithinClassTarget::Listing { row, node: index });
        graph = graph.child(preview_card(node, &camera, k, target));
    }
    graph
}

fn preview_status(message: &str, zoom: f32, k: &Kit) -> El {
    row()
        .w_full()
        .h(BOUNDARY_GRAPH_HEIGHT * zoom)
        .center_y()
        .px(16.0)
        .child(text(message).font(k.ty.small).color(k.c.text_muted).wrap())
}
