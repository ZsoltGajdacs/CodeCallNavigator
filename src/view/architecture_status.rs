//! Result and evidence controls shared by Boundaries canvas and listing.
use crate::{
    app::State, engine_client::ArchitectureSupport, navigation::ViewMode, presentation::Overlay,
    projection::architecture_boundaries::Summary, theme,
};
use codecallnavigator::architecture::style::{Mode, Style};
use rune::{El, ScrollSpec, col, row, text};
use rune_kit::{Button, ControlSize, Kit, ScrollBar, Select};

pub(super) fn panel(state: &State, k: &Kit, layer: &mut Vec<El>) -> Option<El> {
    if state.nav.view != ViewMode::Boundaries {
        return None;
    }
    let summary = current_summary(state);
    let details_open = state.ui.overlay == Some(Overlay::ArchitectureEvidence);
    let heading = row()
        .center_y()
        .gap(8.0)
        .child(text("Style").font(k.ty.small).color(k.c.text_muted))
        .child(selector(summary, state, k, layer))
        .children(
            summary
                .filter(|summary| !summary.details.is_empty())
                .map(|_| {
                    Button::new(if details_open {
                        "Hide evidence"
                    } else {
                        "Style evidence"
                    })
                    .control_size(ControlSize::Small)
                    .on_press(State::toggle_architecture_evidence)
                    .build(k)
                    .key("architecture-evidence")
                }),
        );
    let message = match summary {
        Some(summary) => summary.message.as_str(),
        None if state.view_is_current() && state.nav.boundary_gateway.is_some() => {
            state.graph_view.message.as_str()
        }
        None => "",
    };
    Some(
        theme::floating_surface(k)
            .key("architecture-status")
            .max_w(panel_width(state))
            .padding(8.0)
            .child(heading)
            .children(
                (!message.is_empty())
                    .then(|| text(message).font(k.ty.small).color(k.c.text_muted).wrap()),
            )
            .children(state.graph_view.boundary_overview.as_ref().map(|_| {
                text(overview_hint(state))
                    .font(k.ty.small)
                    .color(k.c.text_muted)
                    .wrap()
                    .on_layout(|state: &mut State, rect| {
                        state.set_style_panel_bottom(rect[1] + rect[3] + 8.0);
                    })
            }))
            .children(
                summary
                    .filter(|_| details_open)
                    .map(|summary| details(summary, state, k)),
            ),
    )
}

fn overview_hint(state: &State) -> &'static str {
    if state.graph_view.call_map().is_some() {
        return "Select a class or connection to inspect its links";
    }
    if state.visual_selection.is_some() {
        "Esc clears the class trace"
    } else {
        "Select a class to trace its links"
    }
}

fn current_summary(state: &State) -> Option<&Summary> {
    if !state.view_is_current() {
        return None;
    }
    if state.in_connection_listing() {
        state.connection_listing.architecture_summary.as_ref()
    } else {
        state.graph_view.architecture_summary.as_ref()
    }
}

fn panel_width(state: &State) -> f32 {
    (state.viewport[0] - 24.0).clamp(200.0, 560.0)
}

fn selector(summary: Option<&Summary>, state: &State, k: &Kit, layer: &mut Vec<El>) -> El {
    let auto_available = summary.is_none_or(|summary| summary.auto_available);
    let support = state
        .query_context
        .as_ref()
        .and_then(|context| context.cached_architecture_support());
    let supports = |style| {
        support.map_or_else(
            || {
                summary.is_none_or(|summary| summary.styles_available)
                    && ArchitectureSupport::legacy_supports(style)
            },
            |support| support.supports(style),
        )
    };
    let styles = Style::ALL
        .into_iter()
        .filter(|&style| supports(style))
        .map(architecture_style_label);
    let options = auto_available
        .then_some("Auto")
        .into_iter()
        .chain(["Call boundaries"])
        .chain(styles)
        .collect::<Vec<_>>();
    let current = match state.nav.boundary_style {
        Mode::Auto if !auto_available => "Auto unavailable".to_owned(),
        Mode::Auto => "Auto".to_owned(),
        Mode::Calls => "Call boundaries".to_owned(),
        Mode::Explicit { style } if !supports(style) => {
            format!("{} unavailable", architecture_style_label(style))
        }
        Mode::Explicit { style } => architecture_style_label(style).to_owned(),
    };
    Select::new("boundary-style", &options)
        .label("Boundary architecture style")
        .current(Some(&current))
        .open(state.ui.overlay == Some(Overlay::BoundaryStyle))
        .on_toggle(State::toggle_boundary_style)
        .on_close(State::close_overlay)
        .on_choose(|state: &mut State, value, _| {
            let mode = match value {
                "Auto" => Some(Mode::Auto),
                "Call boundaries" => Some(Mode::Calls),
                _ => Style::ALL
                    .into_iter()
                    .find(|&style| architecture_style_label(style) == value)
                    .map(|style| Mode::Explicit { style }),
            };
            if let Some(mode) = mode {
                state.set_boundary_style(mode);
            }
        })
        .build(k, layer)
}

fn architecture_style_label(style: Style) -> &'static str {
    match style {
        Style::Hexagonal => "Hexagonal",
        Style::CleanOnion => "Clean / Onion",
        Style::BoundedContext => "Bounded Context",
        style => style.label(),
    }
}

fn details(summary: &Summary, state: &State, k: &Kit) -> El {
    let width = panel_width(state) - 16.0;
    col()
        .key("architecture-evidence-details")
        .w(width)
        .max_h(240.0)
        .scroll(ScrollSpec::default())
        .scroll_bars_xy(k)
        .child(
            col().w_full().gap(6.0).padding(8.0).children(
                summary
                    .details
                    .iter()
                    .map(|detail| text(detail).font(k.ty.small).color(k.c.text_base).wrap()),
            ),
        )
}
