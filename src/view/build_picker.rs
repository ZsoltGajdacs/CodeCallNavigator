//! Shared build picker for immediate settings edits and manual analysis confirmation.
use crate::{
    app::State, build_discovery::Phase, jobs::AnalysisPurpose, presentation::Overlay, theme,
};
use codecallnavigator::discovery::BuildIdentity;
use rune::{Align, El, Side, col, row, text};
use rune_kit::{
    Button, ButtonVariant, Checkbox, IconButton, IconButtonVariant, Kit, ScrollBar, TextInput,
    popover,
};
use std::collections::BTreeSet;

pub(super) fn button(state: &State, k: &Kit) -> El {
    let open = state.ui.overlay == Some(Overlay::Builds);
    let button = Button::new("Analysis settings…")
        .variant(ButtonVariant::Outline)
        .disabled(state.project_job_busy())
        .on_press(State::open_builds)
        .build(k)
        .key("find-builds")
        .expanded(open)
        .w_full();
    if open {
        button
    } else {
        button.help(selected_summary(state))
    }
}

fn selected_summary(state: &State) -> String {
    let names: Vec<_> = state
        .targets
        .iter()
        .filter(|choice| choice.selected)
        .map(|choice| choice.target.label.as_str())
        .collect();
    if names.is_empty() {
        "No builds selected".into()
    } else {
        format!("Selected builds:\n{}", names.join("\n"))
    }
}

pub(super) fn layer(state: &State, k: &Kit, layers: &mut Vec<El>) {
    let (title, draft, anchor, sort_by_depth) = match &state.ui.overlay {
        Some(Overlay::Builds) => ("Builds", None, "project-picker-trigger", false),
        Some(Overlay::ConfirmAnalysis(draft, AnalysisPurpose::MainGraph)) => {
            ("Build Targets", Some(draft), "project-picker-trigger", true)
        }
        Some(Overlay::ConfirmAnalysis(draft, AnalysisPurpose::CompareWorktree(_))) => (
            "Build Targets",
            Some(draft),
            "comparison-snapshot-after-prepare",
            false,
        ),
        _ => return,
    };
    let size = state.source_popup.interaction.window;
    let width = 420.0_f32.min((size[0] - 16.0).max(1.0));
    let height = 480.0_f32.min((size[1] - 16.0).max(1.0));
    let mut panel = col()
        .key("build-picker")
        .role("dialog")
        .label(title)
        .w(width)
        .max_h(height)
        .min_h(0.0)
        .padding(12.0)
        .gap(theme::SPACE)
        .child(
            row()
                .w_full()
                .center_y()
                .justify_between()
                .child(text(title).font(k.ty.ui_medium).color(k.c.text_base))
                .child(
                    IconButton::new(k.glyph.close)
                        .variant(IconButtonVariant::Ghost)
                        .label("Close builds")
                        .on_press(State::close_overlay)
                        .build(k)
                        .key("close-builds"),
                ),
        )
        .child(
            col()
                .key("builds-scroll")
                .w_full()
                .shrink()
                .min_h(0.0)
                .scroll(rune::ScrollSpec {
                    stick_bottom: false,
                })
                .child(contents(state, k, draft, sort_by_depth))
                .scroll_bar(k),
        )
        .focus_return(anchor)
        .modal(true, State::close_overlay)
        .anchored_fit(anchor, Side::Bottom, Align::Start, 8.0);
    if draft.is_some() {
        panel = panel.child(confirmation_actions(state, k));
    }
    layers.push(popover::raised(k, panel, k.radius.md));
}

fn confirmation_actions(state: &State, k: &Kit) -> El {
    row()
        .w_full()
        .gap(theme::SPACE)
        .justify_end()
        .child(
            Button::new("Cancel")
                .variant(ButtonVariant::Outline)
                .on_press(State::close_overlay)
                .build(k)
                .key("cancel-analysis-confirmation"),
        )
        .child(
            Button::new("Start analysis")
                .variant(ButtonVariant::Submit)
                .disabled(!state.can_confirm_analysis())
                .on_press(State::confirm_analysis)
                .build(k)
                .key("confirm-analysis"),
        )
}

fn contents(
    state: &State,
    k: &Kit,
    draft: Option<&BTreeSet<BuildIdentity>>,
    sort_by_depth: bool,
) -> El {
    let message = match &state.build_discovery.phase {
        Phase::Loading => Some("Looking for build files…"),
        Phase::Failed(error) => Some(error.as_str()),
        _ if state.targets.is_empty() => {
            Some("No builds found. Choose a folder with a supported build file.")
        }
        _ => None,
    };
    if let Some(message) = message {
        return text(message)
            .key("build-picker-message")
            .w_full()
            .wrap_anywhere()
            .font(k.ty.text_small)
            .color(k.c.text_muted);
    }
    let indices = if sort_by_depth {
        state.build_discovery.confirmation_order(&state.targets)
    } else {
        (0..state.targets.len()).collect()
    };
    let mut list = col()
        .w_full()
        .gap(theme::SPACE)
        .children(indices.into_iter().map(|index| {
            let choice = &state.targets[index];
            let checked = draft.map_or(choice.selected, |draft| {
                draft.contains(&choice.target.identity())
            });
            Checkbox::new(checked)
                .label(&choice.target.label)
                .hide_label()
                .on_toggle(move |s: &mut State| s.toggle_picker_build(index))
                .build(k)
                .key(format!("build-{index}"))
                .w_full()
                .child(
                    text(&choice.target.label)
                        .a11y_hidden()
                        .font(k.ty.text_small)
                        .color(k.c.text_base)
                        .min_w(0.0)
                        .grow(1.0)
                        .wrap_anywhere(),
                )
        }));
    if draft.is_some_and(|selected| state.confirmation_has_cargo(selected)) {
        list = list.child(cargo_settings(state, k));
    }
    list
}

fn cargo_settings(state: &State, k: &Kit) -> El {
    let draft = &state.ui.cargo_draft;
    let mut controls = col()
        .key("cargo-settings")
        .w_full()
        .gap(theme::SPACE)
        .child(text("Cargo").font(k.ty.ui_medium).color(k.c.text_base))
        .child(
            TextInput::new(&draft.features)
                .label("Cargo features")
                .placeholder("Feature names separated by commas")
                .width(None)
                .on_edit(|s: &mut State| &mut s.ui.cargo_draft.features)
                .build(k)
                .key("cargo-features"),
        )
        .child(
            TextInput::new(&draft.target)
                .label("Cargo target triple")
                .placeholder("Project default target")
                .width(None)
                .on_edit(|s: &mut State| &mut s.ui.cargo_draft.target)
                .build(k)
                .key("cargo-target"),
        )
        .child(
            Checkbox::new(!draft.no_default_features)
                .label("Use default Cargo features")
                .on_toggle(|s: &mut State| {
                    s.ui.cargo_draft.no_default_features = !s.ui.cargo_draft.no_default_features;
                })
                .build(k)
                .key("cargo-default-features"),
        );
    if let Err(error) = draft.settings() {
        controls = controls.child(
            text(error.to_string())
                .font(k.ty.text_small)
                .color(k.c.text_muted)
                .wrap_anywhere(),
        );
    }
    controls
}
