//! Exercise architecture mode switching through the real CLI-backed desktop.
mod functional_core;
mod vertical_slice;

pub(super) use vertical_slice::verify_vertical_slice;

use super::{Runtime, State, click, settle};
use crate::{
    connection_listing::Preview,
    navigation::SavedSession,
    projection::{GraphView, architecture_boundaries::Summary},
};
use codecallnavigator::architecture::style::{Mode, Style};
use std::{fs, path::Path};

pub(super) fn verify_selector(runtime: &mut Runtime<State>) {
    settle(runtime, |state| {
        state.view_is_current() && state.graph_view.architecture_summary.is_some()
    });
    let summary = runtime
        .state
        .graph_view
        .architecture_summary
        .as_ref()
        .unwrap();
    let auto = summary.auto_available;
    if auto {
        assert_explained_fallback(summary);
        assert!(runtime.state.graph_view.call_map().is_some());
    }
    click(runtime, "boundary-style-trigger");
    click(runtime, if auto { "option5" } else { "option4" });
    settle(runtime, |state| {
        state.view_is_current()
            && state.nav.boundary_style
                == Mode::Explicit {
                    style: Style::Layered,
                }
    });
    assert!(
        runtime
            .state
            .graph_view
            .architecture_summary
            .as_ref()
            .is_some_and(|summary| {
                summary
                    .details
                    .iter()
                    .any(|line| line.starts_with("Layered · "))
            })
    );
    click(runtime, "architecture-evidence");
    assert!(runtime.find("architecture-evidence-details").is_some());
    click(runtime, "architecture-evidence");
    verify_build_modules(runtime, auto);
    click(runtime, "boundary-style-trigger");
    click(runtime, if auto { "option1" } else { "option0" });
    settle(runtime, |state| {
        state.view_is_current() && state.nav.boundary_style == Mode::Calls
    });
    assert!(runtime.state.graph_view.call_map().is_some());
    assert!(
        runtime
            .state
            .graph_view
            .nodes
            .iter()
            .any(|node| node.boundary_gateway.is_some())
    );
}

fn assert_explained_fallback(summary: &Summary) {
    assert_eq!(summary.selected, None);
    assert!(
        summary.message.contains("call boundaries"),
        "{}",
        summary.message
    );
    for prefix in ["Build Modules · ", "Missing · "] {
        assert!(
            summary.details.iter().any(|line| line.starts_with(prefix)),
            "Auto fallback is missing {prefix:?}: {:?}",
            summary.details
        );
    }
}

pub(super) fn verify_structural_match() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().canonicalize().unwrap();
    configure_contexts(&root);
    let snapshot = super::analyze_existing(&root);
    let mut runtime = super::desktop(snapshot, &root);
    click(&mut runtime, "view-mode-trigger");
    click(&mut runtime, "option2");
    settle(&mut runtime, |state| {
        state.view_is_current() && state.graph_view.architecture_summary.is_some()
    });
    let summary = runtime
        .state
        .graph_view
        .architecture_summary
        .as_ref()
        .unwrap();
    assert_eq!(summary.selected, Some(Style::BoundedContext), "{summary:?}");
    assert!(summary.message.contains("Structural match"), "{summary:?}");
    assert!(
        summary.message.contains("Domain intent unverified"),
        "{summary:?}"
    );
    assert!(
        summary
            .details
            .iter()
            .any(|detail| detail.starts_with("Observed · ")),
        "{summary:?}"
    );
    click(&mut runtime, "architecture-evidence");
    assert!(runtime.find("architecture-evidence-details").is_some());
}

fn configure_contexts(root: &Path) {
    super::configure_typescript_project(root);
    fs::write(
        root.join("tsconfig.json"),
        r#"{"compilerOptions":{"strict":true,"target":"ES2022","types":[]},"include":["contexts/**/*.ts"]}"#,
    )
    .unwrap();
    for (file, source) in [
        (
            "ordering/domain/Order.ts",
            "export class Order { constructor(readonly key: string) {} }",
        ),
        (
            "inventory/domain/Stock.ts",
            "export class Stock { constructor(readonly quantity: number) {} }",
        ),
        (
            "inventory/contracts/StockView.ts",
            r#"
import { Stock } from '../domain/Stock';
export class StockView {
  constructor(readonly available: number) {}
  static read(key: string): StockView {
    const stock = new Stock(key.length);
    return new StockView(stock.quantity);
  }
}
"#,
        ),
        (
            "ordering/translation/StockTranslator.ts",
            r#"
import { Order } from '../domain/Order';
import { StockView } from '../../inventory/contracts/StockView';
export class StockTranslator {
  static translate(order: Order): StockView {
    return StockView.read(order.key);
  }
}
"#,
        ),
    ] {
        let path = root.join("contexts").join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, source).unwrap();
    }
}

const BUILD_MODULES: Mode = Mode::Explicit {
    style: Style::BuildModules,
};

fn verify_build_modules(runtime: &mut Runtime<State>, auto: bool) {
    click(runtime, "boundary-style-trigger");
    click(runtime, if auto { "option2" } else { "option1" });
    settle(runtime, |state| {
        state.view_is_current() && state.nav.boundary_style == BUILD_MODULES
    });
    let (group, member_count) = module_with_connections(&runtime.state.graph_view);
    open_module_from_listing(runtime, &group, member_count);
    verify_module_focus(runtime, &group, member_count);

    click(runtime, "overview");
    settle(runtime, |state| {
        state.view_is_current() && state.in_connection_listing()
    });
    click(runtime, "segment0");
    settle(runtime, |state| {
        state.view_is_current() && state.in_connection_canvas()
    });
}

fn module_with_connections(view: &GraphView) -> (String, usize) {
    let module = view
        .boundary_boxes
        .iter()
        .find(|group| {
            group
                .members
                .iter()
                .any(|&index| view.nodes[index].label.contains("dbService"))
        })
        .expect("Recorded module contains dbService");
    assert!(view.edges.iter().any(|edge| {
        module.members.contains(&edge.from)
            && module.members.contains(&edge.to)
            && view.nodes[edge.from].label.contains("dbService")
            && view.nodes[edge.to].label.contains("orderDao")
            && !edge.snapshot_edges.is_empty()
    }));
    assert!(module.members.len() > 5);
    (module.key.clone(), module.members.len())
}

fn open_module_from_listing(runtime: &mut Runtime<State>, group: &str, member_count: usize) {
    click(runtime, "segment1");
    settle(runtime, |state| {
        state.view_is_current() && state.in_connection_listing()
    });
    let key = format!("architecture-group-{group}");
    super::reveal_overview_card(runtime, &key);
    settle(runtime, |state| {
        let card = state
            .connection_listing
            .cards
            .iter()
            .find(|card| card.key == key)
            .unwrap();
        match &card.preview {
            Preview::Ready(view) => {
                assert_eq!(view.nodes.len(), 5);
                assert_eq!(view.omitted_nodes, member_count - 5);
                true
            }
            Preview::Pending(_) => false,
            Preview::Failed(error) => panic!("Build Modules preview failed: {error}"),
        }
    });
    click(runtime, &format!("open-{key}"));
    settle(runtime, |state| {
        state.view_is_current() && state.in_build_module_focus()
    });
}

fn verify_module_focus(runtime: &mut Runtime<State>, group: &str, member_count: usize) {
    click(runtime, "depth-trigger");
    click(runtime, "option0");
    settle(runtime, |state| {
        state.view_is_current() && state.nav.build_module_focus_all
    });
    assert_eq!(
        runtime.state.graph_view.boundary_boxes[0].members.len(),
        member_count
    );

    let saved = serde_json::to_value(runtime.state.session()).unwrap();
    let restored: SavedSession = serde_json::from_value(saved).unwrap();
    assert_eq!(restored.navigation.boundary_style, BUILD_MODULES);
    assert_eq!(
        restored.navigation.architecture_group.as_deref(),
        Some(group)
    );
    assert!(restored.navigation.build_module_focus_all);
}
