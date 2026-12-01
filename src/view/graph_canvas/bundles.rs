//! Keyboard- and pointer-activatable labels anchored to crossing routes.
use crate::{app::State, edges, projection::boundary_overview::Bundle, theme};
use rune::{Cursor, El, el, text};
use rune_kit::Kit;

pub(super) fn labels<'a>(state: &'a State, k: &'a Kit) -> impl Iterator<Item = El> + 'a {
    state
        .graph_view
        .boundary_overview
        .as_ref()
        .into_iter()
        .flat_map(|overview| overview.bundles.iter().enumerate())
        .filter(move |(index, _)| {
            !super::compact_overview(state) || state.expanded_boundary_bundle() == Some(*index)
        })
        .filter_map(move |(index, bundle)| label(state, k, index, bundle))
}

fn label(state: &State, k: &Kit, index: usize, bundle: &Bundle) -> Option<El> {
    let count = bundle.edges.len();
    let expanded = state.expanded_boundary_bundle() == Some(index);
    let (action, marker) = if expanded {
        ("Collapse", "−")
    } else {
        ("Expand", "+")
    };
    let kind = edges::BundleKind::of(bundle, &state.graph_view.edges);
    let color = kind.color(k);
    let (symbol, detail) = match kind {
        edges::BundleKind::Direct => ("", ""),
        edges::BundleKind::Mixed => (" ?", ", includes direct calls and other relationships"),
        edges::BundleKind::Uncertain => (
            " ?",
            ", includes uncertain targets or other relationship types",
        ),
    };
    let caption = format!("{marker} {count}{symbol}");
    let size = [caption.chars().count() as f32 * 7.0 + 12.0, 22.0];
    let camera = &state.nav.camera;
    let world = size.map(|length| length / camera.zoom);
    let center = state.canvas_geometry().bundle_label(index);
    let origin = [center[0] - world[0] / 2.0, center[1] - world[1] / 2.0];
    if !camera.shows_box(origin, world, state.viewport) {
        return None;
    }
    let [x, y] = camera.screen(origin);
    Some(
        k.interactive(
            el().key(format!("boundary-bundle-{index}"))
                .absolute(x, y)
                .size(size[0], size[1])
                .center()
                .radius(6.0)
                .border(1.0, color.alpha(0.6))
                .fill(theme::card_surface(k, false, false))
                .child(
                    text(caption)
                        .font(theme::mono(10.0, 600.0))
                        .color(color)
                        .inert(),
                ),
        )
        .role("button")
        .focusable(true)
        .cursor(Cursor::Pointer)
        .expanded(expanded)
        .label(format!("{action} {count} crossing relationships{detail}"))
        .on_press(move |state: &mut State| {
            state.toggle_overview_bundle(index);
        }),
    )
}
