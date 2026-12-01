//! Shared class-card control and native breakdown for graph, preview and Compare.
use crate::{
    app::State,
    connection_listing::Preview,
    flow_comparison::{SideId, class_present},
    presentation::{Overlay, WithinClassTarget},
    projection::card_metrics,
};
use codecallnavigator::model::{RelationshipClassification, RelationshipKind, TargetResolution};
use rune::{El, Shape, TextStyle, canvas, col, row, text};
use rune_kit::{Button, ButtonVariant, Kit, Placement, popover};
use std::collections::BTreeMap;

impl WithinClassTarget {
    fn key(&self) -> String {
        match *self {
            Self::Graph(node) => format!("within-class-graph-{node}"),
            Self::Listing { row, node } => format!("within-class-listing-{row}-{node}"),
            Self::Compare { side, node, .. } => {
                format!("within-class-compare-{}-{node}", side.index())
            }
        }
    }
}

pub(crate) fn trigger(
    k: &Kit,
    target: WithinClassTarget,
    details: Details<'_>,
    scale: f32,
) -> Option<El> {
    let (name, total) = details.indicator();
    if total == 0 {
        return None;
    }
    Some(
        row()
            .key(target.key())
            .w_full()
            .h(card_metrics::WITHIN_CLASS_HEIGHT * scale)
            .center_y()
            .gap(5.0 * scale)
            .role("button")
            .label(format!("{total} relationships within {name}"))
            .focusable(true)
            .press_on_return()
            .hover(k.c.text_accent.alpha(0.08))
            .on_press(move |state: &mut State| {
                state.close_source();
                state.flow_comparison.previews.dismiss();
                let overlay = Overlay::WithinClass(target.clone());
                let opening = state.ui.overlay.as_ref() != Some(&overlay);
                state.ui.overlay = opening.then_some(overlay);
            })
            .child(
                text(format!("↶  {total} within class"))
                    .font(TextStyle::new((13.0 * scale).max(7.0), 500.0))
                    .color(k.c.text_accent)
                    .truncate(),
            ),
    )
}

type Rows = BTreeMap<RelationshipClassification, u64>;

pub(super) fn layer(state: &State, k: &Kit, layers: &mut Vec<El>) {
    let Some(Overlay::WithinClass(target)) = &state.ui.overlay else {
        return;
    };
    let Some(details) = details(state, target) else {
        return;
    };
    let (name, rows) = details.breakdown();
    let anchor = target.key();
    let content = col()
        .key("within-class-popover")
        .role("dialog")
        .label(format!("Relationships within {name}"))
        .focus_return(&anchor)
        .modal(true, State::close_overlay)
        .modal_wheel_outside(true)
        .w(260.0)
        .min_h(0.0)
        .padding(12.0)
        .gap(8.0)
        .child(
            text(name)
                .font(k.ty.body_medium)
                .color(k.c.text_base)
                .wrap(),
        )
        .child(popover::fit_scroll(
            col().gap(6.0).children(
                rows.into_iter()
                    .map(|(kind, count)| detail_row(k, kind, count)),
            ),
        ))
        .child(
            Button::new("Close")
                .variant(ButtonVariant::Ghost)
                .on_press(State::close_overlay)
                .build(k),
        );
    layers.push(rune_kit::scrim("within-class-scrim", State::close_overlay));
    layers.push(popover::anchored(
        k,
        popover::raised(k, content, k.radius.md),
        &anchor,
        Placement::RightStart,
        6.0,
    ));
}

pub(crate) fn dismiss_missing(state: &mut State) -> bool {
    if let Some(Overlay::WithinClass(target)) = &state.ui.overlay
        && details(state, target).is_none()
    {
        return state.dismiss_within_class();
    }
    false
}

pub(crate) enum Details<'a> {
    Node(&'a crate::projection::ViewNode),
    Compare(&'a str, &'a BTreeMap<TargetResolution, u64>),
}

impl Details<'_> {
    fn indicator(&self) -> (&str, u64) {
        match *self {
            Self::Node(node) => (&node.label, node.within_class.counts.values().sum()),
            Self::Compare(name, counts) => (name, counts.values().sum()),
        }
    }

    fn breakdown(&self) -> (&str, Rows) {
        match *self {
            Self::Node(node) => (
                &node.label,
                grouped(
                    node.within_class
                        .counts
                        .iter()
                        .map(|(&kind, &count)| (kind, count)),
                ),
            ),
            Self::Compare(name, counts) => (
                name,
                grouped(counts.iter().map(|(&resolution, &count)| {
                    (
                        RelationshipClassification {
                            kind: RelationshipKind::Call,
                            resolution,
                        },
                        count,
                    )
                })),
            ),
        }
    }
}

fn details<'a>(state: &'a State, target: &WithinClassTarget) -> Option<Details<'a>> {
    if state.flow_comparison.controls.visible != matches!(target, WithinClassTarget::Compare { .. })
        || (!state.flow_comparison.controls.visible && state.flow_workspace.current.is_some())
    {
        return None;
    }
    let details = match *target {
        WithinClassTarget::Graph(index) => Details::Node(graph_node(state, index)?),
        WithinClassTarget::Listing { row, node } => Details::Node(listing_node(state, row, node)?),
        WithinClassTarget::Compare {
            side,
            node,
            revision,
        } => compare_details(state, side, node, revision)?,
    };
    let empty = match details {
        Details::Node(node) => node.within_class.counts.is_empty(),
        Details::Compare(_, counts) => counts.is_empty(),
    };
    (!empty).then_some(details)
}

fn graph_node(state: &State, index: usize) -> Option<&crate::projection::ViewNode> {
    let node = state.graph_view.nodes.get(index)?;
    let visible = state.view_is_current()
        && !state.in_connection_listing()
        && !super::graph_canvas::compact_overview(state)
        && state.nav.camera.shows_box(
            state.canvas_geometry().node_position(index),
            node.size,
            state.viewport,
        );
    visible.then_some(node)
}

fn listing_node(state: &State, row: usize, node: usize) -> Option<&crate::projection::ViewNode> {
    if !state.in_connection_listing() {
        return None;
    }
    let Preview::Ready(view) = &state.connection_listing.cards.get(row)?.preview else {
        return None;
    };
    view.nodes.get(node)
}

fn compare_details(
    state: &State,
    side: SideId,
    index: usize,
    revision: u64,
) -> Option<Details<'_>> {
    let workspace = &state.flow_comparison;
    if !workspace.controls.visible || workspace.view_revision() != revision {
        return None;
    }
    let pair = workspace.class_pair()?;
    let class = pair.graph.nodes.get(index)?;
    let visible = class_present(class, side)
        && pair.cameras[side.index()].shows(
            pair.layout.nodes.get(index)?,
            workspace.viewports[side.index()],
        );
    if !visible {
        return None;
    }
    Some(Details::Compare(
        class.short_name.as_deref().unwrap_or(&class.name),
        compare_counts(class, side),
    ))
}

pub(crate) fn compare_counts(
    node: &codecallnavigator::artifact::comparison_changes::ClassNode,
    side: SideId,
) -> &BTreeMap<TargetResolution, u64> {
    match side {
        SideId::Before => &node.before_within_class_calls,
        SideId::After => &node.after_within_class_calls,
    }
}

fn grouped(counts: impl IntoIterator<Item = (RelationshipClassification, u64)>) -> Rows {
    let mut rows = Rows::new();
    for (mut classification, count) in counts {
        if classification.resolution != TargetResolution::Direct
            || classification.kind != RelationshipKind::Call
        {
            classification.resolution = TargetResolution::Other;
        }
        *rows.entry(classification).or_default() += count;
    }
    rows
}

fn detail_row(k: &Kit, classification: RelationshipClassification, count: u64) -> El {
    let label = match classification.kind {
        RelationshipKind::Call if classification.resolution == TargetResolution::Direct => {
            "Direct calls"
        }
        RelationshipKind::Call => "Uncertain calls",
        RelationshipKind::FunctionReference => "References",
        kind => crate::relationship::labels::kind(kind),
    };
    let (color, dashed) = crate::edges::appearance(classification, k);
    let swatch = crate::edges::route(Shape::new(), &[[0.0, 6.0], [26.0, 6.0]], color, dashed);
    row()
        .w_full()
        .gap(8.0)
        .center_y()
        .child(canvas(swatch).size(26.0, 12.0).inert())
        .child(text(label).grow(1.0).color(k.c.text_base))
        .child(text(count.to_string()).color(k.c.text_muted))
}
