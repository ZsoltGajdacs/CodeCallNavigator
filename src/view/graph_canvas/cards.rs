//! Native card presentation; interaction policy remains in graph_interaction.
use crate::{
    app::State, camera::Camera, graph_emphasis::GraphEmphasis, graph_interaction,
    presentation::WithinClassTarget, projection::ViewNode, projection::card_metrics as metrics,
    theme, view::within_class,
};
use rune::{Drag, El, ScrollSpec, TextStyle, col, el, row, text};
use rune_kit::{Kit, ScrollBar};
use std::time::Duration;

pub(super) fn node_card(state: &State, index: usize, k: &Kit, emphasis: &GraphEmphasis) -> El {
    let placed = PlacedCard::on_canvas(state, index);
    let node = placed.node;
    let selected = emphasis.is_anchor(index);
    let scale = state.nav.camera.zoom;
    let mut card = card_frame(placed, &state.nav.camera, selected, k)
        .key(format!("graph-card-{}", node.key))
        .child(card_controls(state, index, selected, k));
    let compact = super::compact_overview(state);
    if !compact {
        card = card.children(summary_control(
            node,
            WithinClassTarget::Graph(index),
            scale,
            k,
        ));
    }
    if !compact && !node.methods.is_empty() {
        card = card.child(method_list(node, scale, k));
    }
    card.opacity(emphasis.card_opacity(index) * state.graph_motion.opacity(index))
}

fn card_controls(state: &State, index: usize, selected: bool, k: &Kit) -> El {
    let placed = PlacedCard::on_canvas(state, index);
    let node = placed.node;
    let header = graph_header(state, placed, selected, k).key(format!("graph-node-{index}"));
    let can_trace_gateway = state.graph_view.boundary_overview.is_some()
        && !super::compact_overview(state)
        && (node.architecture_group.is_some() || node.boundary_gateway.is_some());
    if !can_trace_gateway {
        return header;
    }
    let scale = state.nav.camera.zoom;
    let header_width = (node.size[0] - 2.0 * metrics::PADDING) * scale - 45.0;
    row()
        .w_full()
        .center_y()
        .gap(3.0)
        .child(header.w(header_width.max(1.0)))
        .child(trace_button(node, index, scale, k))
}

fn trace_button(node: &ViewNode, index: usize, scale: f32, k: &Kit) -> El {
    let key = node.key.clone();
    k.interactive(
        el().w(42.0)
            .h((28.0 * scale).max(15.0))
            .center()
            .radius(4.0)
            .border(1.0, k.c.border_base)
            .child(text("Trace").font(k.ty.small).color(k.c.text_base).inert()),
    )
    .role("button")
    .focusable(true)
    .label(format!("Trace relationships for {}", node.label))
    .key(format!("boundary-trace-{index}"))
    .on_press(move |state: &mut State| state.trace_boundary_class(key.clone()))
}

fn graph_header(state: &State, placed: PlacedCard<'_>, selected: bool, k: &Kit) -> El {
    let node = placed.node;
    let scale = state.nav.camera.zoom;
    let header = if super::compact_overview(state) {
        el().w_full().h(metrics::HEADER_HEIGHT * scale)
    } else {
        node_header(node, CardStyle::new(selected, scale), k)
    };
    if state.in_connection_canvas() {
        if node.entry_root {
            let symbol = node.key.clone();
            return header
                .role("button")
                .focusable(true)
                .label(format!("Open entry point {}", node.label))
                .on_press(move |state: &mut State| state.focus_entry_point(symbol.clone()));
        }
        if let Some(group) = node.architecture_group.clone() {
            return header
                .role("button")
                .focusable(true)
                .label(format!("Open architecture group from {}", node.label))
                .on_press(move |state: &mut State| {
                    state.focus_architecture_boundary(group.clone())
                });
        }
        if let Some(gateway) = node.boundary_gateway.clone() {
            return header
                .role("button")
                .focusable(true)
                .label(format!("Open {} boundary", node.label))
                .on_press(move |state: &mut State| state.focus_boundary(gateway.clone()));
        }
    }
    if state.graph_view.boundary_overview.is_some() {
        return trace_action(header, placed);
    }
    node_actions(header, placed)
}

pub(crate) fn preview_card(
    node: &ViewNode,
    camera: &Camera,
    k: &Kit,
    target: Option<WithinClassTarget>,
) -> El {
    let card = card_frame(
        PlacedCard {
            node,
            position: node.position,
        },
        camera,
        false,
        k,
    )
    .child(node_header(node, CardStyle::new(false, camera.zoom), k));
    match target {
        Some(target) => card.children(summary_control(node, target, camera.zoom, k)),
        None => card.inert(),
    }
}

fn summary_control(node: &ViewNode, target: WithinClassTarget, scale: f32, k: &Kit) -> Option<El> {
    within_class::trigger(k, target, within_class::Details::Node(node), scale)
}

#[derive(Clone, Copy)]
struct PlacedCard<'a> {
    node: &'a ViewNode,
    position: [f32; 2],
}

impl<'a> PlacedCard<'a> {
    fn on_canvas(state: &'a State, index: usize) -> Self {
        Self {
            node: &state.graph_view.nodes[index],
            position: state.canvas_geometry().node_position(index),
        }
    }

    fn hover_node(self) -> ViewNode {
        ViewNode {
            position: self.position,
            ..self.node.clone()
        }
    }
}

fn card_frame(placed: PlacedCard<'_>, camera: &Camera, selected: bool, k: &Kit) -> El {
    let node = placed.node;
    let point = camera.screen(placed.position);
    let scale = camera.zoom;
    let border = if node.cyclic {
        theme::uncertain(k)
    } else if selected {
        k.c.text_accent
    } else {
        k.c.text_muted.alpha(0.3)
    };
    col()
        .absolute(point[0], point[1])
        .size(node.size[0] * scale, node.size[1] * scale)
        .radius(metrics::RADIUS)
        .border(if selected { 2.0 } else { 1.0 }, border)
        .fill(theme::card_surface(
            k,
            selected,
            node.application_start
                || node.entry_root
                || node.boundary_gateway.is_some()
                || node.architecture_entry,
        ))
        .padding(metrics::PADDING * scale)
        .gap(metrics::ROW_GAP * scale)
        .clip_rounded(metrics::RADIUS)
}

struct CardStyle {
    scale: f32,
    title: TextStyle,
}

impl CardStyle {
    fn new(selected: bool, scale: f32) -> Self {
        Self {
            scale,
            title: TextStyle::new(
                ((if selected { 18.0 } else { 14.0 }) * scale).max(8.0),
                600.0,
            ),
        }
    }
}

fn node_header(node: &ViewNode, style: CardStyle, k: &Kit) -> El {
    let scale = style.scale;
    let detail = node_detail(node);
    col()
        .w_full()
        .h(metrics::HEADER_HEIGHT * scale)
        .min_h(0.0)
        .justify_center()
        .gap(3.0 * scale)
        .child(
            text(&node.label)
                .font(style.title)
                .color(k.c.text_base)
                .wrap_anywhere()
                .max_lines(2),
        )
        .child(
            text(detail)
                .font(TextStyle::new((11.0 * scale).max(7.0), 400.0))
                .color(k.c.text_muted)
                .truncate(),
        )
}

fn trace_action(header: El, placed: PlacedCard<'_>) -> El {
    let node = placed.node;
    let key = node.key.clone();
    let hover_node = placed.hover_node();
    header
        .on_hover_change(move |state: &mut State, inside, tx| {
            state.hover_source(hover_node.clone(), inside, tx)
        })
        .role("button")
        .focusable(true)
        .label(format!("Trace relationships for {}", node.label))
        .on_press(move |state: &mut State| state.trace_boundary_class(key.clone()))
}

fn node_actions(header: El, placed: PlacedCard<'_>) -> El {
    let node = placed.node;
    let key = node.key.clone();
    let drill_key = key.clone();
    let member = node.member;
    let hover_node = placed.hover_node();
    let detail = node_detail(node);
    header
        .on_hover_change(move |s: &mut State, inside, tx| {
            s.hover_source(hover_node.clone(), inside, tx)
        })
        .role("button")
        .label(format!(
            "{} · {} · {}",
            node.label, node.description, detail
        ))
        .help(&node.description)
        .focusable(true)
        .on_press_tx(move |state: &mut State, tx| {
            let interval = graph_interaction::double_click_interval();
            state.press_graph_node(key.clone(), member, interval);
            tx.wake_after(Duration::from_secs_f64(interval));
        })
        .on_double_press(move |state: &mut State| {
            state.drill_graph_node(drill_key.clone(), member);
        })
}

fn method_list(node: &ViewNode, scale: f32, k: &Kit) -> El {
    let mut rows = col().w_full().gap(0.0);
    for method in &node.methods {
        let member = method.member;
        rows = rows.child(
            el().key(format!("graph-method-{member}"))
                .w_full()
                .h(metrics::MEMBER_HEIGHT * scale)
                .min_h(metrics::MEMBER_HEIGHT * scale)
                .center_y()
                .px(3.0 * scale)
                .radius(3.0)
                .hover(k.c.text_accent.alpha(0.12))
                .role("button")
                .label(format!("{} · {}", method.label, method.description))
                .help(&method.description)
                .focusable(true)
                .on_press(move |state: &mut State| state.focus_graph_method(member))
                .child(
                    text(&method.label)
                        .font(theme::mono((11.0 * scale).max(7.0), 400.0))
                        .color(k.c.text_base)
                        .truncate(),
                ),
        );
    }
    col()
        .key(format!("graph-methods-{}", node.key))
        .w_full()
        .h(metrics::MEMBER_HEIGHT * node.methods.len().min(metrics::MAX_MEMBERS) as f32 * scale)
        .min_h(0.0)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        // The canvas leaves wheels over this viewport to Rune's native scrolling.
        // Its own hit target keeps blank row space from panning the graph.
        .on_drag(|_: &mut State, _: &mut Drag, _| {})
        .on_magnify(|_: &mut State, _, _| true)
        .child(rows)
        .scroll_bar(k)
}

pub(crate) fn node_detail(node: &ViewNode) -> String {
    match node.member {
        None if node.count > 0 && !node.within_class.counts.is_empty() => {
            format!("{} symbols", node.count)
        }
        None if node.count > 0 => format!(
            "{} symbols · {} links inside",
            node.count, node.internal_edges
        ),
        Some(_) if node.application_start => format!("Application start · {}", node.detail),
        _ => node.detail.clone(),
    }
}

pub(super) fn ghost(state: &State, node: &ViewNode, opacity: f32, k: &Kit) -> El {
    let point = state.nav.camera.screen(node.position);
    let scale = state.nav.camera.zoom;
    col()
        .key(format!("departing-{}", node.key))
        .absolute(point[0], point[1])
        .size(node.size[0] * scale, node.size[1] * scale)
        .radius(metrics::RADIUS)
        .fill(theme::card_surface(k, false, false))
        .border(1.0, k.c.text_muted.alpha(0.3))
        .padding(metrics::PADDING * scale)
        .opacity(opacity)
        .child(
            text(&node.label)
                .font(TextStyle::new((14.0 * scale).max(8.0), 600.0))
                .color(k.c.text_base)
                .truncate(),
        )
        .inert()
}
