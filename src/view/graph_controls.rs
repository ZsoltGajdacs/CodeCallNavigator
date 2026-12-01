//! Graph navigation controls; all graph transitions remain application actions.
use crate::{
    app::State,
    icons,
    navigation::{ConnectionMode, GraphPresentation, ViewMode},
    presentation::Overlay,
    projection::FlowDirection,
    theme,
};
use rune::{Color, El, col, el, row, text};
use rune_kit::{
    Button, ButtonVariant, ControlSize, IconButton, IconButtonVariant, Kit, SegmentedControl,
    Select,
};

const DIRECTIONS: [FlowDirection; 2] = [FlowDirection::Callers, FlowDirection::Callees];
const CONNECTION_MODES: [ConnectionMode; 2] = [ConnectionMode::Overview, ConnectionMode::Listing];
const ALL_DEPTHS: &str = "All";

#[path = "graph_filters.rs"]
mod graph_filters;
pub use graph_filters::filters;

pub(crate) fn depth_select(key: &str, depth: u32, maximum: u32) -> Select {
    let values = (1..=maximum)
        .map(|value| value.to_string())
        .collect::<Vec<_>>();
    Select::new(key, &values)
        .label("Neighborhood depth")
        .current(Some(&depth.to_string()))
        .width(52.0)
        .disabled(maximum == 1)
}

pub fn footer(state: &State, k: &Kit, layer: &mut Vec<El>) -> El {
    let project = state.nav.view == ViewMode::Project;
    let compact_width = if state.in_connection_canvas() {
        640.0
    } else {
        510.0
    };
    let compact = !project && state.viewport[0] < compact_width;
    let gap = if compact { 4.0 } else { 8.0 };
    let padding = if compact { 4.0 } else { 8.0 };
    let size = if compact {
        ControlSize::Small
    } else {
        ControlSize::Large
    };
    let scope = scope_controls(state, k, layer, compact);
    let zoom = zoom(state, k, size).children(page_control(state, k, size));
    if project && project_controls_wrap(state) {
        col()
            .key("graph-footer")
            .padding(padding)
            .gap(6.0)
            .child(scope)
            .child(zoom)
    } else {
        row()
            .key("graph-footer")
            .padding(padding)
            .gap(gap)
            .center_y()
            .child(scope)
            .child(separator(k))
            .child(zoom)
    }
}

fn page_control(state: &State, k: &Kit, size: ControlSize) -> Option<El> {
    if !state.view_is_current() || state.graph_view.pages <= 1 {
        return None;
    }
    let (page, pages) = (state.nav.page + 1, state.graph_view.pages);
    let evidence = state.nav.architecture_group.is_some();
    let label = match (evidence, size == ControlSize::Small) {
        (true, _) => format!("Evidence {page}/{pages}"),
        (false, true) => format!("{page}/{pages}"),
        (false, false) => format!("Page {page}/{pages}"),
    };
    let help = if evidence {
        "Next architecture evidence page"
    } else {
        "Next graph page"
    };
    Some(
        Button::new(label)
            .help(format!("Page {page} of {pages} · {help}"))
            .control_size(size)
            .on_press(State::next_graph_page)
            .build(k)
            .key("next-page"),
    )
}

fn project_controls_wrap(state: &State) -> bool {
    let width = if state.has_graph_focus() && !state.nav.show_path {
        460.0
    } else {
        650.0
    };
    state.viewport[0] < width || state.graph_view.pages > 1
}

fn graph_depth(state: &State) -> Option<Select> {
    match state.nav.presentation() {
        GraphPresentation::Focused if state.in_build_module_focus() => {
            let depth = (!state.nav.build_module_focus_all).then_some(state.nav.depth);
            Some(all_depth_select(depth, "Module depth"))
        }
        GraphPresentation::Project | GraphPresentation::Focused => {
            Some(depth_select("depth", state.nav.depth, 64))
        }
        GraphPresentation::Overview(view) => Some(all_depth_select(
            state.nav.overview_depth(view),
            "Overview depth",
        )),
        GraphPresentation::Listing(_) => None,
    }
}

fn all_depth_select(depth: Option<u32>, label: &str) -> Select {
    let values = std::iter::once(ALL_DEPTHS.to_owned())
        .chain((1..=64).map(|depth| depth.to_string()))
        .collect::<Vec<_>>();
    let current = depth.map_or_else(|| ALL_DEPTHS.to_owned(), |depth| depth.to_string());
    Select::new("depth", &values)
        .label(label)
        .current(Some(&current))
}

fn choose_depth(state: &mut State, value: &str) {
    let depth = value.parse::<u32>().ok();
    if value != ALL_DEPTHS && depth.is_none() {
        state.close_overlay();
    } else if state.in_connection_canvas() {
        state.set_overview_depth(depth);
    } else if state.in_build_module_focus() {
        state.set_build_module_focus_depth(depth);
    } else if let Some(depth) = depth {
        state.set_depth(depth);
    } else {
        state.close_overlay();
    }
}

fn scope_controls(state: &State, k: &Kit, layer: &mut Vec<El>, compact: bool) -> El {
    let mut scope = row().gap(if compact { 4.0 } else { 8.0 }).center_y();
    if !compact {
        scope = scope.child(
            rune::icon(&icons::CODE_SLASH, 16.0)
                .color(k.c.text_base)
                .a11y_hidden(),
        );
    }
    scope = scope.child(view_control(state, k, layer));
    scope = scope.child(match state.nav.presentation() {
        GraphPresentation::Project => direction_control(state, k),
        GraphPresentation::Focused => el(),
        GraphPresentation::Overview(_) | GraphPresentation::Listing(_) => {
            connection_control(state, k)
        }
    });
    if let Some(depth) = graph_depth(state) {
        let depth = depth
            .open(state.ui.overlay == Some(Overlay::Depth))
            .on_toggle(State::toggle_depth)
            .on_close(State::close_overlay)
            .on_choose(|s: &mut State, value, _| choose_depth(s, value))
            .build(k, layer);
        scope = scope
            .child(separator(k))
            .child(text("Depth").font(k.ty.small).color(k.c.text_muted))
            .child(depth);
    }
    scope
}

fn separator(k: &Kit) -> El {
    el().w(1.0).h(20.0).fill(k.c.border_muted).a11y_hidden()
}

fn direction_control(state: &State, k: &Kit) -> El {
    if state.has_graph_focus() && !state.nav.show_path {
        return el();
    }
    SegmentedControl::new(
        &["Callers", "Callees"],
        DIRECTIONS.iter().position(|d| *d == state.nav.direction),
    )
    .label("Relationship direction")
    .width(Some(166.0))
    .on_pick(|s: &mut State, i, _| s.set_direction(DIRECTIONS[i]))
    .build(k)
    .key("direction")
}

fn connection_control(state: &State, k: &Kit) -> El {
    SegmentedControl::new(
        &["Overview", "Listing"],
        CONNECTION_MODES
            .iter()
            .position(|mode| Some(*mode) == state.nav.connection_mode()),
    )
    .label("Connection view presentation")
    .fit()
    .on_pick(|state: &mut State, index, _| state.set_connection_mode(CONNECTION_MODES[index]))
    .build(k)
    .key("connection-mode")
}

fn zoom(state: &State, k: &Kit, size: ControlSize) -> El {
    let zoom = if state.in_connection_listing() {
        (!state.connection_listing.cards.is_empty()).then_some(state.connection_listing.zoom())
    } else {
        Some(state.nav.camera.zoom)
    };
    camera_controls_with_density(
        k,
        CameraControls {
            fit_key: "fit",
            zoom_in_key: "zoom-in",
            zoom_out_key: "zoom-out",
            zoom,
            size,
        },
        size == ControlSize::Small && state.in_connection_canvas(),
        |state, action| {
            if state.in_connection_listing() {
                match action {
                    CameraAction::Fit => state.connection_listing.fit(),
                    CameraAction::Zoom(factor) => state.connection_listing.magnify(factor),
                }
            } else {
                match action {
                    CameraAction::Fit => state.fit_graph(),
                    CameraAction::Zoom(factor) => state.zoom(factor),
                }
            }
        },
    )
}

pub(crate) enum CameraAction {
    Fit,
    Zoom(f32),
}

pub(crate) struct CameraControls<'a> {
    pub fit_key: &'a str,
    pub zoom_in_key: &'a str,
    pub zoom_out_key: &'a str,
    pub zoom: Option<f32>,
    pub size: ControlSize,
}

pub(crate) fn camera_controls(
    k: &Kit,
    controls: CameraControls<'_>,
    on_action: impl Fn(&mut State, CameraAction) + Copy + 'static,
) -> El {
    camera_controls_with_density(k, controls, false, on_action)
}

fn camera_controls_with_density(
    k: &Kit,
    controls: CameraControls<'_>,
    compact: bool,
    on_action: impl Fn(&mut State, CameraAction) + Copy + 'static,
) -> El {
    let CameraControls {
        fit_key,
        zoom_in_key,
        zoom_out_key,
        zoom,
        size,
    } = controls;
    let fit = move |s: &mut State| on_action(s, CameraAction::Fit);
    let fit = if compact {
        IconButton::new(&icons::OUTLINE_EXPAND)
            .label("Fit")
            .help("Fit")
            .variant(IconButtonVariant::GhostMuted)
            .control_size(size)
            .disabled(zoom.is_none())
            .on_press(fit)
            .build(k)
    } else {
        Button::new("Fit")
            .icon(&icons::OUTLINE_EXPAND)
            .variant(ButtonVariant::Ghost)
            .control_size(size)
            .disabled(zoom.is_none())
            .on_press(fit)
            .build(k)
    };
    row()
        .gap(6.0)
        .center_y()
        .child(fit.key(fit_key))
        .child(
            IconButton::new(&icons::MINUS)
                .label("Zoom out")
                .help("Zoom out")
                .variant(IconButtonVariant::GhostMuted)
                .control_size(size)
                .disabled(zoom.is_none())
                .on_press(move |s: &mut State| on_action(s, CameraAction::Zoom(0.8)))
                .build(k)
                .key(zoom_out_key),
        )
        .children((!compact).then(|| {
            text(zoom.map_or_else(|| "—".into(), zoom_label))
                .font(k.ty.ui)
                .color(k.c.text_muted)
                .min_w(40.0)
        }))
        .child(
            IconButton::new(&icons::PLUS)
                .label("Zoom in")
                .help("Zoom in")
                .variant(IconButtonVariant::GhostMuted)
                .control_size(size)
                .disabled(zoom.is_none())
                .on_press(move |s: &mut State| on_action(s, CameraAction::Zoom(1.25)))
                .build(k)
                .key(zoom_in_key),
        )
}

fn zoom_label(zoom: f32) -> String {
    if zoom < 0.01 {
        return "<1%".into();
    }
    format!("{:.0}%", zoom * 100.0)
}

pub fn legend(k: &Kit) -> El {
    col()
        .key("relationship-legend")
        .w_full()
        .gap(8.0)
        .child(legend_entry(
            "legend-calls",
            "Directly resolved calls",
            line_sample(k.c.text_muted, false),
            k,
        ))
        .child(legend_entry(
            "legend-other",
            "Other relationships",
            line_sample(theme::uncertain(k), true),
            k,
        ))
        .child(legend_entry(
            "legend-references",
            "Function references",
            line_sample(theme::callback(k), true),
            k,
        ))
        .child(legend_entry(
            "legend-cycle",
            "Cycle",
            el().w(40.0)
                .h(12.0)
                .radius(4.0)
                .border(1.5, theme::uncertain(k)),
            k,
        ))
}

fn legend_entry(key: &str, label: &str, sample: El, k: &Kit) -> El {
    row()
        .key(key)
        .w_full()
        .gap(12.0)
        .center_y()
        .child(el().w(44.0).h(16.0).center_y().child(sample.a11y_hidden()))
        .child(
            text(label)
                .grow(1.0)
                .min_w(0.0)
                .wrap()
                .font(k.ty.ui)
                .color(k.c.text_base),
        )
}

fn line_sample(color: Color, dashed: bool) -> El {
    if !dashed {
        return el().w(40.0).h(2.0).radius(1.0).fill(color);
    }
    row()
        .gap(4.0)
        .children((0..4).map(|_| el().w(7.0).h(2.0).radius(1.0).fill(color)))
}

fn view_control(state: &State, k: &Kit, layer: &mut Vec<El>) -> El {
    let modes = [
        (ViewMode::Project, "Project"),
        (ViewMode::EntryPoints, "Entry Points"),
        (ViewMode::Boundaries, "Boundaries"),
    ];
    let labels = modes.map(|(_, label)| label);
    let current = modes
        .iter()
        .find(|(mode, _)| *mode == state.nav.view)
        .map(|(_, label)| *label);
    Select::new("view-mode", &labels)
        .label("Graph view")
        .current(current)
        .width(116.0)
        .open(state.ui.overlay == Some(Overlay::ViewMode))
        .on_toggle(|s: &mut State| {
            s.ui.overlay = if s.ui.overlay == Some(Overlay::ViewMode) {
                None
            } else {
                Some(Overlay::ViewMode)
            };
        })
        .on_close(State::close_overlay)
        .on_choose(move |s: &mut State, value, _| {
            if let Some((mode, _)) = modes.iter().find(|(_, label)| *label == value) {
                s.set_view_mode(*mode);
            }
            s.close_overlay();
        })
        .build(k, layer)
}
