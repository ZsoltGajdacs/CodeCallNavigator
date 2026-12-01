//! Exercise class selection, saved previews, and call changes on actual drawn frames.
use super::{
    Driver, Phase, PopupKind, PopupStep, Step, change_key, class_depth::DepthStep, focused,
    outline::require_closed_preview, preview_drawn, require_pane_labels,
};
use crate::{
    app::State,
    flow_comparison::{ClassPair, SideId},
};
use anyhow::{Context, Result, ensure};
use codecallnavigator::artifact::comparison_changes::GraphChange;
use rune::{Key, KeyEvent, Mods, Runtime, runtime::ElementInfo};

const WITHIN_CLASS_POPOVER: &str = "within-class-popover";

impl Driver {
    pub(super) fn class_flow_action(
        &mut self,
        runtime: &mut Runtime<State>,
        step: Step,
    ) -> Result<()> {
        match step {
            Step::Class => {
                if let Some(key) = self.outline_class_key(runtime)? {
                    self.click(runtime, &key, Phase::FlowFirst(Step::ClassDrawn));
                }
            }
            Step::OpenClassSummary(side) => {
                let (key, _) = class_summary(runtime, side)?;
                self.click(
                    runtime,
                    &key,
                    Phase::FlowFirst(Step::ClassSummaryOpen(side)),
                );
            }
            Step::ClassSummaryOpen(side)
                if visible_key(&runtime.elements(), WITHIN_CLASS_POPOVER) =>
            {
                assert_class_summary_open(runtime, side)?;
                runtime.key(KeyEvent {
                    key: Key::Escape,
                    mods: Mods::default(),
                });
                self.phase = Phase::FlowFirst(Step::ClassSummaryClosed(side));
            }
            Step::HoverClass => {
                let pair = runtime
                    .state
                    .flow_comparison
                    .class_pair()
                    .context("No class graph")?;
                if self
                    .input
                    .hover(runtime, &node_key(SideId::After, &pair.graph.root))
                {
                    self.phase = Phase::FlowFirst(Step::ClassHovered);
                }
            }
            Step::FocusClassNeighbor => {
                self.input.hover(runtime, "comparison-base");
                if !focused(runtime, &neighbor_key(runtime)?) {
                    tab(runtime);
                }
            }
            _ => {}
        }
        Ok(())
    }

    pub(super) fn class_flow_observed(
        &mut self,
        runtime: &Runtime<State>,
        step: Step,
    ) -> Result<()> {
        match step {
            Step::ClassByKeyboardDrawn if class_graph_drawn(runtime)? => {
                require_closed_preview(runtime)?;
                self.report.check("class_opened_from_outline_with_enter");
                self.phase = Phase::FlowFirst(Step::SelectMethod);
            }
            Step::ClassDrawn if class_graph_drawn(runtime)? => {
                require_closed_preview(runtime)?;
                require_class_labels(runtime)?;
                self.report.check("class_call_changes_drawn");
                self.phase = Phase::FlowFirst(Step::OpenClassSummary(SideId::Before));
            }
            Step::ClassSummaryClosed(side) => self.observe_class_summary_close(runtime, side)?,
            Step::ClassHovered if preview_drawn(runtime, "Leaf(2)") => {
                self.report.check("class_source_diff_drawn_on_hover");
                self.phase = PopupKind::Class.phase(PopupStep::Enter);
            }
            Step::FocusClassNeighbor
                if focused(runtime, &neighbor_key(runtime)?) && excerpt_drawn(runtime, "=> 23") =>
            {
                self.report.check("class_saved_excerpt_drawn_on_focus");
                self.phase = Phase::FlowFirst(Step::Depth(DepthStep::Open(2)));
            }
            _ => {}
        }
        Ok(())
    }

    fn observe_class_summary_close(
        &mut self,
        runtime: &Runtime<State>,
        side: SideId,
    ) -> Result<()> {
        let elements = runtime.elements();
        if visible_key(&elements, WITHIN_CLASS_POPOVER) {
            return Ok(());
        }
        ensure!(
            runtime.state.flow_comparison.controls.visible,
            "Escape closed Compare instead of the class summary"
        );
        let (key, _) = class_summary(runtime, side)?;
        ensure!(
            visible_key(&elements, &key),
            "Escape left the class diagram"
        );
        self.phase = Phase::FlowFirst(match side {
            SideId::Before => Step::OpenClassSummary(SideId::After),
            SideId::After => {
                self.report.check("within_class_counts_shown_per_revision");
                Step::HoverClass
            }
        });
        Ok(())
    }

    pub(super) fn outline_class_key(&self, runtime: &Runtime<State>) -> Result<Option<String>> {
        let id = runtime
            .state
            .flow_comparison
            .changes
            .rows
            .iter()
            .find_map(|row| {
                (row.symbol.as_deref() == Some(&self.config.cases[0].symbol))
                    .then_some(row.class_id.as_deref())
                    .flatten()
            })
            .context("The changed fixture method has no owning class row")?;
        Ok(change_key(runtime, id))
    }
}

fn class_summary(runtime: &Runtime<State>, side: SideId) -> Result<(String, u64)> {
    let pair = runtime
        .state
        .flow_comparison
        .class_pair()
        .context("No class graph")?;
    let index = pair.root;
    let class = &pair.graph.nodes[index];
    let (counts, expected) = match side {
        SideId::Before => (&class.before_within_class_calls, 3),
        SideId::After => (&class.after_within_class_calls, 4),
    };
    let direct = counts
        .get(&codecallnavigator::model::TargetResolution::Direct)
        .copied()
        .unwrap_or_default();
    ensure!(
        direct == expected,
        "{side:?} fixture should emit {expected} direct calls within Cases, got {direct}"
    );
    Ok((
        format!("within-class-compare-{}-{index}", side.index()),
        expected,
    ))
}

fn assert_class_summary_open(runtime: &Runtime<State>, side: SideId) -> Result<()> {
    let (_, count) = class_summary(runtime, side)?;
    let elements = runtime.elements();
    let popup = elements
        .iter()
        .find(|element| element.key.as_deref() == Some(WITHIN_CLASS_POPOVER) && visible(element))
        .context("No visible within-class popover")?;
    let count = count.to_string();
    for text in ["Direct calls", &count] {
        ensure!(
            elements.iter().any(|element| {
                element.path.starts_with(&popup.path)
                    && element.text.as_deref() == Some(text)
                    && visible(element)
            }),
            "{side:?} popover did not draw {text}"
        );
    }
    Ok(())
}

fn require_class_labels(runtime: &Runtime<State>) -> Result<()> {
    let pair = runtime
        .state
        .flow_comparison
        .class_pair()
        .context("No class graph")?;
    let elements = runtime.elements();
    require_pane_labels(&elements, "+ Cases", "RevisionFixture.Cases")?;
    for (side, neighbor) in [
        (SideId::Before, "OldNeighbor"),
        (SideId::After, "NewNeighbor"),
    ] {
        require_card_label(&elements, side, &pair.graph.root, "Cases")?;
        require_card_label(&elements, side, named_node(pair, neighbor)?, neighbor)?;
    }
    Ok(())
}

fn require_card_label(elements: &[ElementInfo], side: SideId, id: &str, name: &str) -> Result<()> {
    let name_key = super::observation::address(side).key(&format!("class-name-{id}"));
    let text = format!("+ {name}");
    let card_key = node_key(side, id);
    let owner = format!("public · RevisionFixture.{name}");
    ensure!(
        elements.iter().any(|element| {
            element.key.as_deref() == Some(&name_key)
                && element.text.as_deref() == Some(&text)
                && visible(element)
        }),
        "{side:?} class card must draw {text}"
    );
    ensure!(
        elements.iter().any(|element| {
            element.key.as_deref() == Some(&card_key) && element.help.as_deref() == Some(&owner)
        }),
        "{side:?} class card {name} must provide its qualified name in help"
    );
    Ok(())
}

pub(super) fn class_graph_drawn(runtime: &Runtime<State>) -> Result<bool> {
    let Some(pair) = runtime.state.flow_comparison.class_pair() else {
        return Ok(false);
    };
    let removed = named_node(pair, "OldNeighbor")?;
    let added = named_node(pair, "NewNeighbor")?;
    let elements = runtime.elements();
    let expected = [
        Redirect {
            side: SideId::Before,
            shown: removed,
            hidden: added,
            status: GraphChange::Removed,
            label: "Removed",
        },
        Redirect {
            side: SideId::After,
            shown: added,
            hidden: removed,
            status: GraphChange::Added,
            label: "Added",
        },
    ];
    Ok(expected.iter().all(|side| side.drawn(pair, &elements)))
}

struct Redirect<'a> {
    side: SideId,
    shown: &'a str,
    hidden: &'a str,
    status: GraphChange,
    label: &'a str,
}

impl Redirect<'_> {
    fn drawn(&self, pair: &ClassPair, elements: &[ElementInfo]) -> bool {
        let root = &pair.graph.root;
        let visible_nodes = [root.as_str(), self.shown]
            .iter()
            .all(|id| visible_key(elements, &node_key(self.side, id)));
        let hidden_node = !visible_key(elements, &node_key(self.side, self.hidden));
        visible_nodes && hidden_node && self.link_drawn(pair, elements)
    }

    fn link_drawn(&self, pair: &ClassPair, elements: &[ElementInfo]) -> bool {
        let root = &pair.graph.root;
        let key = super::observation::address(self.side)
            .key(&format!("class-link-{root}-{}", self.shown));
        let matches_fixture =
            pair.graph.links.iter().any(|link| {
                &link.from == root && link.to == self.shown && link.status == self.status
            });
        matches_fixture
            && elements.iter().any(|element| {
                element.key.as_deref() == Some(&key)
                    && element
                        .text
                        .as_deref()
                        .is_some_and(|text| text.contains(self.label))
                    && visible(element)
            })
    }
}

fn neighbor_key(runtime: &Runtime<State>) -> Result<String> {
    let pair = runtime
        .state
        .flow_comparison
        .class_pair()
        .context("No class graph")?;
    Ok(node_key(SideId::After, named_node(pair, "NewNeighbor")?))
}

pub(super) fn named_node<'a>(pair: &'a ClassPair, name: &str) -> Result<&'a str> {
    pair.graph
        .nodes
        .iter()
        .find(|node| node.name.rsplit('.').next() == Some(name))
        .map(|node| node.id.as_str())
        .with_context(|| format!("Fixture class graph omitted {name}"))
}

pub(super) fn node_key(side: SideId, id: &str) -> String {
    super::observation::address(side).key(&format!("class-{id}"))
}

pub(super) fn visible_key(nodes: &[ElementInfo], key: &str) -> bool {
    nodes
        .iter()
        .any(|element| element.key.as_deref() == Some(key) && visible(element))
}

fn visible(element: &ElementInfo) -> bool {
    !element.exiting && element.visible[2].min(element.visible[3]) > 0.0
}

pub(super) fn excerpt_drawn(runtime: &Runtime<State>, excerpt: &str) -> bool {
    runtime.elements().iter().any(|element| {
        visible(element)
            && element.path.contains("/comparison-unified-source")
            && element
                .text
                .as_deref()
                .is_some_and(|text| text.contains(excerpt))
    })
}

fn tab(runtime: &mut Runtime<State>) {
    runtime.key(rune::KeyEvent {
        key: rune::Key::Tab,
        mods: rune::Mods::default(),
    });
}
