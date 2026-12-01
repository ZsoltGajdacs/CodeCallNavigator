mod declarations;
mod package_ownership;

use self::declarations::OwnedFiles;
pub(super) use self::declarations::declaration_owner;
use super::{Assessment, Connection, ConnectionKind};
use crate::{
    architecture::FACTS_VERSION,
    entry_points::{http_route_names, recognized_symbols},
    graph::Filter,
    model::{Edge, GraphData, Node, RelationshipKind, TargetResolution, Visibility},
    search::ClassIdentity,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub(super) struct Evidence {
    pub classes: BTreeMap<ClassIdentity, ClassFacts>,
    pub connections: BTreeMap<Link, Attribution>,
    pub gaps: Vec<String>,
    pub methods: BTreeMap<(ClassIdentity, String), Vec<ResolvedMethod>>,
}

#[derive(Default)]
pub(super) struct ClassFacts {
    pub name: String,
    pub path: Vec<String>,
    pub namespace: Vec<String>,
    pub module: Option<Vec<String>>,
    pub module_open: Option<bool>,
    pub exposed_module_api: bool,
    pub named_interface: bool,
    pub entry: bool,
    pub visibility: Option<Visibility>,
    pub declaration_visibility: Option<Visibility>,
    pub exported: Option<bool>,
    pub interface: bool,
    pub annotations: BTreeSet<String>,
}

pub(super) struct ResolvedMethod {
    pub name: String,
    pub symbol: Option<String>,
    pub referenced_types: BTreeSet<ClassIdentity>,
    pub called_types: BTreeSet<ClassIdentity>,
    pub parameter_types: BTreeSet<ClassIdentity>,
    pub parameter_signature: Option<String>,
    pub return_type: Option<ClassIdentity>,
    pub called_symbols: Vec<String>,
    pub effect: Option<crate::architecture::MethodEffect>,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Link {
    pub from: ClassIdentity,
    pub to: ClassIdentity,
    pub kind: ConnectionKind,
}

#[derive(Default)]
pub(super) struct Attribution {
    pub provenance: BTreeSet<String>,
    pub resolutions: BTreeSet<TargetResolution>,
}

impl Attribution {
    pub(super) fn connection(
        &self,
        link: &Link,
        assessment: Assessment,
        reason: &str,
    ) -> Connection {
        Connection {
            from: link.from.clone(),
            to: link.to.clone(),
            kind: link.kind,
            assessment,
            reason: reason.into(),
            provenance: self.provenance.clone(),
            resolutions: self.resolutions.clone(),
        }
    }
}

impl Evidence {
    pub(super) fn from_graph(data: &GraphData) -> Self {
        let mut facts = Self::default();
        let files = facts.collect_graph(data, |node| !node.is_test && !node.is_generated);
        if let Some(saved) = data
            .architecture
            .as_ref()
            .filter(|facts| facts.version == FACTS_VERSION)
        {
            facts.collect_declarations(&saved.files, &files, true);
            facts.collect_package_annotations(&saved.files);
        } else {
            facts.gaps.push("No saved compiler declaration inventory. Refresh to collect the evidence supported by the analyzer.".into());
        }
        facts
    }

    pub(super) fn for_build_modules(data: &GraphData, filter: &Filter) -> Self {
        let mut facts = Self::default();
        facts.collect_graph(data, |node| filter.accepts_node(node));
        if let Some(saved) = data
            .architecture
            .as_ref()
            .filter(|facts| facts.version == FACTS_VERSION)
        {
            // Project ownership comes from visible graph classes. Resolve declarations
            // against the full inventory first so hiding a class cannot resolve ambiguity.
            let mut declarations = Self::default();
            let production = declarations.collect_classes(data, |node| {
                !node.container.is_empty() && !node.is_test && !node.is_generated
            });
            declarations.collect_declarations(&saved.files, &production, false);
            for (link, attribution) in declarations.connections {
                if facts.contains_endpoints(&link) {
                    facts
                        .connections
                        .entry(link)
                        .or_default()
                        .provenance
                        .extend(attribution.provenance);
                }
            }
        }
        facts
    }

    fn contains_endpoints(&self, link: &Link) -> bool {
        self.classes.contains_key(&link.from) && self.classes.contains_key(&link.to)
    }

    fn collect_graph<'a>(
        &mut self,
        data: &'a GraphData,
        include: impl Fn(&Node) -> bool,
    ) -> OwnedFiles<'a> {
        let visible = |node: &Node| !node.container.is_empty() && include(node);
        let files = self.collect_classes(data, visible);
        for edge in &data.edges {
            self.collect_edge(data, edge, visible);
        }
        files
    }

    fn collect_classes<'a>(
        &mut self,
        data: &'a GraphData,
        visible: impl Fn(&Node) -> bool,
    ) -> OwnedFiles<'a> {
        let entries: BTreeSet<_> = recognized_symbols(data)
            .chain(http_route_names(data).into_keys())
            .collect();
        let mut files = OwnedFiles::new();
        for node in data.nodes.iter().filter(|node| visible(node)) {
            let class = ClassIdentity::from_node(node);
            files
                .entry((&node.build, &node.project, &node.file))
                .or_default()
                .insert(class.clone());
            let metadata = self.classes.entry(class).or_default();
            metadata.collect(node, &entries);
        }
        files
    }

    fn collect_edge(&mut self, data: &GraphData, edge: &Edge, visible: impl Fn(&Node) -> bool) {
        let Some((from, to)) = edge_classes(data, edge.from, edge.to, visible) else {
            return;
        };
        let classification = edge.classification();
        let kind = match classification.kind {
            RelationshipKind::Call => ConnectionKind::Call,
            RelationshipKind::Other if edge.kind == "implements" => ConnectionKind::Implementation,
            _ => return,
        };
        let attribution = self
            .connections
            .entry(Link {
                from,
                to: to.clone(),
                kind,
            })
            .or_default();
        if !edge.provenance.is_empty() {
            attribution.provenance.insert(edge.provenance.clone());
        }
        attribution.resolutions.insert(classification.resolution);
        if kind == ConnectionKind::Implementation {
            self.classes
                .get_mut(&to)
                .expect("indexed implementation target")
                .interface = true;
        }
    }
}

impl ClassFacts {
    pub(super) fn in_path(&self, tokens: &[&str]) -> bool {
        self.path.iter().any(|part| tokens.contains(&part.as_str()))
    }

    pub(super) fn named_like(&self, suffixes: &[&str]) -> bool {
        suffixes.iter().any(|suffix| self.name.ends_with(suffix))
    }

    fn collect(&mut self, node: &Node, entries: &BTreeSet<&str>) {
        let name = simple_name(&node.container).to_ascii_lowercase();
        let path = package_path(&node.namespace);
        let namespace = namespace_path(&node.namespace);
        // Partial declarations can contribute methods from multiple files.
        if self.name.is_empty() || (&namespace, &name) < (&self.namespace, &self.name) {
            self.name = name;
            self.path = path;
            self.namespace = namespace;
        }
        self.entry |= entries.contains(node.id.as_str());
        if self.visibility != Some(Visibility::Public) {
            self.visibility = match (self.visibility, node.container_visibility) {
                (_, Some(Visibility::Public)) => Some(Visibility::Public),
                (None, visibility) => visibility,
                (visibility, _) => visibility,
            };
        }
    }
}

fn edge_classes(
    data: &GraphData,
    from: u32,
    to: u32,
    visible: impl Fn(&Node) -> bool,
) -> Option<(ClassIdentity, ClassIdentity)> {
    let from = data.nodes.get(from as usize).filter(|node| visible(node))?;
    let to = data.nodes.get(to as usize).filter(|node| visible(node))?;
    let from = ClassIdentity::from_node(from);
    let to = ClassIdentity::from_node(to);
    (from != to).then_some((from, to))
}

pub(super) fn simple_name(name: &str) -> &str {
    let name = name.rsplit(['/', '\\']).next().unwrap_or(name);
    let name = [".tsx", ".ts", ".jsx", ".js"]
        .into_iter()
        .find_map(|suffix| name.strip_suffix(suffix))
        .unwrap_or(name);
    name.rsplit(['.', '$', '+', ':']).next().unwrap_or(name)
}

fn namespace_path(namespace: &str) -> Vec<String> {
    namespace
        .split(['.', '/', '\\', ':'])
        .filter(|part| !part.is_empty())
        .map(str::to_owned)
        .collect()
}

fn package_path(namespace: &str) -> Vec<String> {
    namespace_path(namespace)
        .into_iter()
        .map(|part| part.to_ascii_lowercase())
        .collect()
}
