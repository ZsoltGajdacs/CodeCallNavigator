//! Background build discovery and identity-based selection reconciliation.
use crate::{
    app::{State, TargetChoice},
    discovery, engine_client,
    presentation::Overlay,
};
use anyhow::Context;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
    sync::Arc,
};

pub struct Output {
    pub root: String,
    pub result: Result<Discovered, String>,
}

pub struct Discovered {
    pub canonical_root: PathBuf,
    pub targets: Vec<discovery::BuildTarget>,
}

#[derive(Default)]
pub enum Phase {
    #[default]
    Idle,
    Loading,
    Ready,
    Failed(String),
}

#[derive(Default)]
pub struct Workspace {
    pub phase: Phase,
    root: String,
    pub(crate) canonical_root: Option<PathBuf>,
    previous: Option<BTreeMap<discovery::BuildIdentity, bool>>,
}

impl Workspace {
    fn begin(&mut self, root: &str, targets: &[TargetChoice]) {
        if self.root != root {
            self.previous = None;
            self.canonical_root = None;
        } else if !targets.is_empty() || matches!(self.phase, Phase::Ready) {
            self.previous = Some(
                targets
                    .iter()
                    .map(|choice| (choice.target.identity(), choice.selected))
                    .collect(),
            );
        }
        self.root = root.to_owned();
        self.phase = Phase::Loading;
    }

    fn choices(
        &self,
        state: &State,
        canonical_root: &Path,
        targets: Vec<discovery::BuildTarget>,
    ) -> Vec<TargetChoice> {
        let defaults = root_defaults(canonical_root, &targets);
        targets
            .into_iter()
            .map(|target| {
                let selected = self.is_selected(state, &target, &defaults);
                TargetChoice { target, selected }
            })
            .collect()
    }

    fn is_selected(
        &self,
        state: &State,
        target: &discovery::BuildTarget,
        defaults: &BTreeSet<discovery::BuildIdentity>,
    ) -> bool {
        let identity = target.identity();
        if let Some(previous) = &self.previous {
            return previous
                .get(&identity)
                .copied()
                .unwrap_or_else(|| defaults.contains(&identity));
        }
        if let Some(saved) = &state.saved_targets {
            return saved.contains(&identity);
        }
        if state.saved_builds.is_empty() {
            return defaults.contains(&identity);
        }
        target.kind != "maven" && state.saved_builds.contains(&target.path)
    }

    pub(crate) fn confirmation_order(&self, choices: &[TargetChoice]) -> Vec<usize> {
        let mut indices: Vec<_> = (0..choices.len()).collect();
        if let Some(root) = self.canonical_root.as_deref() {
            indices.sort_by_cached_key(|&index| {
                let target = &choices[index].target;
                (
                    build_depth(root, target).unwrap_or(usize::MAX),
                    target.label.to_lowercase(),
                    target.path.as_path(),
                    target.kind.as_str(),
                )
            });
        }
        indices
    }
}

fn root_defaults(
    root: &Path,
    targets: &[discovery::BuildTarget],
) -> BTreeSet<discovery::BuildIdentity> {
    let root_targets: Vec<_> = targets
        .iter()
        .filter(|target| build_depth(root, target) == Some(0))
        .cloned()
        .collect();
    discovery::default_selection(&root_targets)
}

fn build_depth(root: &Path, target: &discovery::BuildTarget) -> Option<usize> {
    let directory = if matches!(target.kind.as_str(), "maven" | "gradle") {
        target.path.as_path()
    } else {
        target.path.parent()?
    };
    Some(directory.strip_prefix(root).ok()?.components().count())
}

impl State {
    pub fn reset_build_discovery(&mut self) {
        self.jobs.discovery.cancel();
        self.clear_discovery_error();
        self.build_discovery = Workspace::default();
        self.targets.clear();
    }

    fn clear_discovery_error(&mut self) {
        if let Phase::Failed(error) = &self.build_discovery.phase
            && self.warning == *error
        {
            self.warning.clear();
        }
    }

    pub fn open_builds(&mut self) {
        self.cancel_graph_press();
        self.close_source();
        if self.open_project(self.root.text.clone()) {
            self.ui.overlay = Some(Overlay::Builds);
        }
    }

    pub fn discover_root(&mut self) {
        let Some(root) = self.project_open.folder.clone() else {
            return;
        };
        if self.build_discovery.root != root {
            self.targets.clear();
        }
        self.clear_discovery_error();
        self.build_discovery.begin(&root, &self.targets);
        if self.graph.is_none() {
            self.status = "Finding build targets…".into();
        }
        let runtime = self.runtime.clone();
        self.jobs
            .discovery
            .request(PathBuf::from(root), move |path| {
                let root = path.to_string_lossy().into_owned();
                Output {
                    root,
                    result: (|| {
                        let runtime = match runtime {
                            Some(runtime) => runtime,
                            None => Arc::new(crate::runtime::Runtime::discover()?),
                        };
                        let canonical_root = path
                            .canonicalize()
                            .context("Cannot open the selected project folder")?;
                        let targets = engine_client::discover(&runtime, &canonical_root)?.targets;
                        Ok(Discovered {
                            canonical_root,
                            targets,
                        })
                    })()
                    .map_err(|error: anyhow::Error| error.to_string()),
                }
            });
    }
}

pub fn poll(state: &mut State) -> bool {
    let Some(output) = state.jobs.discovery.take() else {
        return false;
    };
    if state.project_open.folder.as_deref() != Some(output.root.as_str()) {
        return false;
    }
    match output.result {
        Ok(Discovered {
            canonical_root,
            targets,
        }) => {
            crate::recent_projects::remember(&mut state.recent_projects, &output.root);
            state.targets = state
                .build_discovery
                .choices(state, &canonical_root, targets);
            state.build_discovery.canonical_root = Some(canonical_root);
            state.build_discovery.phase = Phase::Ready;
            if state.graph.is_none() {
                state.status = format!("{} build targets found", state.targets.len());
            }
            state.dirty_session = true;
        }
        Err(error) => {
            state.build_discovery.phase = Phase::Failed(error.clone());
            state.warning = error;
            state.status = "Could not inspect this folder".into();
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target(name: &str) -> discovery::BuildTarget {
        discovery::BuildTarget {
            path: format!("/repo/{name}.csproj").into(),
            kind: "project".into(),
            language: "csharp".into(),
            label: name.into(),
            cargo: None,
        }
    }
    #[test]
    fn rescan_keeps_deselections_and_defaults_new_targets() {
        let state = State::new();
        let mut workspace = Workspace::default();
        let root = Path::new("/repo");
        workspace.begin("/repo", &[]);
        let nested_solution = discovery::BuildTarget {
            path: "/repo/module/App.sln".into(),
            kind: "solution".into(),
            ..target("App")
        };
        let mut choices = workspace.choices(
            &state,
            root,
            vec![target("A"), target("B"), nested_solution.clone()],
        );
        assert_eq!(
            choices
                .iter()
                .map(|choice| choice.selected)
                .collect::<Vec<_>>(),
            [true, true, false]
        );
        workspace.phase = Phase::Ready;
        choices[0].selected = false;
        workspace.begin("/repo", &choices);
        let rescanned = workspace.choices(&state, root, vec![target("A"), target("C")]);
        assert!(!rescanned[0].selected);
        assert!(rescanned[1].selected);
        workspace.begin("/repo", &choices);
        assert!(!workspace.choices(&state, root, vec![target("A")])[0].selected);
        workspace.begin("/other", &[]);
        let nested_solution = discovery::BuildTarget {
            path: "/other/module/App.sln".into(),
            ..nested_solution
        };
        assert!(!workspace.choices(&state, Path::new("/other"), vec![nested_solution])[0].selected);
    }
    #[test]
    fn empty_rescan_does_not_restore_obsolete_saved_selections() {
        let mut state = State::new();
        state.saved_targets = Some(vec![]);
        let mut workspace = Workspace::default();
        let root = Path::new("/repo");
        workspace.begin("/repo", &[]);
        assert!(!workspace.choices(&state, root, vec![target("A")])[0].selected);
        workspace.phase = Phase::Ready;
        workspace.begin("/repo", &[]);
        assert!(workspace.choices(&state, root, vec![]).is_empty());
        workspace.phase = Phase::Ready;
        workspace.begin("/repo", &[]);
        assert!(workspace.choices(&state, root, vec![target("B")])[0].selected);
    }

    #[test]
    fn root_cargo_defaults_and_saved_nested_cargo_is_restored() {
        let mut state = State::new();
        let workspace = Workspace::default();
        let root = Path::new("/repo");
        let cargo = |path: &str| discovery::BuildTarget {
            path: path.into(),
            kind: "cargo".into(),
            language: "rust".into(),
            label: path.into(),
            cargo: None,
        };
        let manifest = cargo("/repo/Cargo.toml");
        let member = cargo("/repo/member/Cargo.toml");
        let choices = workspace.choices(&state, root, vec![manifest.clone(), member.clone()]);
        assert!(choices[0].selected);
        assert!(!choices[1].selected);

        state.saved_targets = Some(vec![member.identity()]);
        let restored = workspace.choices(&state, root, vec![manifest, member]);
        assert!(!restored[0].selected);
        assert!(restored[1].selected);
    }

    #[test]
    fn confirmation_order_breaks_label_ties_by_path_then_kind() {
        let state = State::new();
        let root = Path::new("/repo");
        let workspace = Workspace {
            canonical_root: Some(root.into()),
            ..Workspace::default()
        };
        let java = |path: &str, kind: &str| discovery::BuildTarget {
            path: path.into(),
            kind: kind.into(),
            language: "java".into(),
            label: "App".into(),
            cargo: None,
        };
        let choices = workspace.choices(
            &state,
            root,
            vec![
                java("/repo/z", "gradle"),
                java("/repo/a", "maven"),
                java("/repo/a", "gradle"),
            ],
        );
        assert_eq!(workspace.confirmation_order(&choices), [2, 1, 0]);
    }

    #[test]
    fn changing_root_discards_old_targets_even_when_discovery_fails() {
        let mut state = State::new();
        state.project_open.folder = Some("/old".into());
        state.build_discovery.root = "/old".into();
        state.targets = vec![TargetChoice {
            target: target("Old"),
            selected: true,
        }];
        state.open_project("/new".into());
        assert!(state.targets.is_empty());
        state.jobs.discovery.request((), |_| Output {
            root: "/new".into(),
            result: Err("Unreadable folder".into()),
        });
        for _ in 0..100 {
            if poll(&mut state) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        assert!(matches!(state.build_discovery.phase, Phase::Failed(_)));
        assert!(state.targets.is_empty());
        state.discover_root();
        assert!(state.warning.is_empty());
        state.jobs.discovery.cancel();
    }
    #[test]
    fn discovery_reset_clears_discovery_error_but_keeps_unrelated_warning() {
        let mut state = State::new();
        state.build_discovery.phase = Phase::Failed("Old folder error".into());
        state.warning = "Old folder error".into();
        state.reset_build_discovery();
        assert!(state.warning.is_empty());
        assert!(matches!(state.build_discovery.phase, Phase::Idle));
        state.build_discovery.phase = Phase::Failed("Old folder error".into());
        state.warning = "Unrelated warning".into();
        state.reset_build_discovery();
        assert_eq!(state.warning, "Unrelated warning");
    }
}
