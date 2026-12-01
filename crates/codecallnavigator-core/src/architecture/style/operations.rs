//! Resolved operation evidence. Class-level graph links cannot compose operation paths.
use super::evidence::{Evidence, ResolvedMethod};
use crate::{
    architecture::EffectSite,
    entry_points::{http_route_names, recognized_symbols},
    model::{Edge, GraphData, Node, RelationshipKind, TargetResolution, Visibility},
    search::ClassIdentity,
};
use std::{
    borrow::Cow,
    collections::{BTreeMap, BTreeSet},
};

pub(super) struct Operations {
    pub operations: BTreeMap<u32, Operation>,
    pub entries: BTreeSet<u32>,
    pub calls: BTreeMap<u32, Vec<u32>>,
    pub order: Vec<u32>,
}

pub(super) struct Operation {
    pub owner: ClassIdentity,
    pub effects: Option<Effects>,
    pub name: String,
    pub public: bool,
    pub has_body: bool,
    pub parameter_signature: Option<String>,
    pub referenced_types: BTreeSet<ClassIdentity>,
    pub called_types: BTreeSet<ClassIdentity>,
    pub parameter_types: BTreeSet<ClassIdentity>,
    pub return_type: Option<ClassIdentity>,
}

pub(super) struct Effects {
    pub known: Vec<EffectSite>,
    pub unknown: Vec<EffectSite>,
    pub calls: Vec<u32>,
    pub unresolved_call: bool,
    pub submitted: Vec<u32>,
}

impl Effects {
    fn bind(
        node: &Node,
        method: Option<&ResolvedMethod>,
        symbols: &SymbolIndex<'_>,
    ) -> Option<Self> {
        let method =
            method.filter(|method| method.symbol.as_deref() == Some(node.signature.as_str()))?;
        if node.language != "csharp" || node.body_unavailable {
            return None;
        }
        let effect = method.effect.as_ref()?;
        let calls: Vec<_> = effect
            .project_symbols
            .iter()
            .filter_map(|target| symbols.find(node, target))
            .collect();
        let submitted = effect
            .submitted_symbols
            .iter()
            .filter_map(|target| symbols.find(node, target))
            .filter(|target| calls.contains(target))
            .collect();
        Some(Self {
            known: effect.known_effects.clone(),
            unknown: effect.unknowns.clone(),
            unresolved_call: effect.project_symbols.len() != calls.len(),
            calls,
            submitted,
        })
    }

    pub(super) fn complete(&self) -> bool {
        self.unknown.is_empty() && !self.unresolved_call
    }
}

impl Operations {
    pub(super) fn collect(data: &GraphData, facts: &Evidence) -> Self {
        let nodes: BTreeMap<_, _> = data
            .nodes
            .iter()
            .enumerate()
            .filter(|(_, node)| operation_node(node))
            .map(|(index, node)| (index as u32, node))
            .collect();
        let recognized: BTreeSet<_> = recognized_symbols(data)
            .chain(http_route_names(data).into_keys())
            .collect();
        let order = stable_order(&nodes);
        let methods = bind_methods(facts, &nodes);
        let mut symbols = SymbolIndex::new(&nodes);
        for (&index, method) in &methods {
            symbols.register_declaration(index, nodes[&index], method);
        }
        let mut calls = direct_calls(data, &nodes);
        connect_declared_calls(&mut calls, &methods, &nodes, &symbols);
        Self {
            operations: nodes
                .iter()
                .map(|(&index, node)| {
                    (
                        index,
                        Operation::new(node, facts, methods.get(&index).copied(), &symbols),
                    )
                })
                .collect(),
            entries: nodes
                .iter()
                .filter(|(_, node)| recognized.contains(node.id.as_str()))
                .map(|(&index, _)| index)
                .collect(),
            calls: order_calls(calls, &nodes),
            order,
        }
    }
}

fn operation_node(node: &Node) -> bool {
    !node.is_test
        && !node.is_generated
        && !node.container.is_empty()
        && !(node.language == "rust" && matches!(node.kind.as_str(), "module" | "type"))
}

fn bind_methods<'a>(
    facts: &'a Evidence,
    nodes: &BTreeMap<u32, &Node>,
) -> BTreeMap<u32, &'a ResolvedMethod> {
    let names = name_counts(nodes);
    nodes
        .iter()
        .filter_map(|(&index, node)| {
            let declarations = facts
                .methods
                .get(&(ClassIdentity::from_node(node), node.file.clone()))?;
            select_method(declarations, node, names[&name_key(node)] == 1)
                .map(|method| (index, method))
        })
        .collect()
}

fn connect_declared_calls(
    calls: &mut BTreeMap<u32, BTreeSet<u32>>,
    methods: &BTreeMap<u32, &ResolvedMethod>,
    nodes: &BTreeMap<u32, &Node>,
    symbols: &SymbolIndex<'_>,
) {
    for (&index, method) in methods {
        let node = nodes[&index];
        let targets = method
            .called_symbols
            .iter()
            .filter_map(|target| symbols.find(node, target));
        calls.entry(index).or_default().extend(targets);
    }
}

fn stable_order(nodes: &BTreeMap<u32, &Node>) -> Vec<u32> {
    let mut order: Vec<_> = nodes.keys().copied().collect();
    order.sort_unstable_by_key(|id| &nodes[id].id);
    order
}

fn order_calls(
    calls: BTreeMap<u32, BTreeSet<u32>>,
    nodes: &BTreeMap<u32, &Node>,
) -> BTreeMap<u32, Vec<u32>> {
    calls
        .into_iter()
        .map(|(from, targets)| {
            let mut targets: Vec<_> = targets.into_iter().collect();
            targets.sort_unstable_by_key(|id| &nodes[id].id);
            (from, targets)
        })
        .collect()
}

impl Operation {
    fn new(
        node: &Node,
        facts: &Evidence,
        method: Option<&ResolvedMethod>,
        symbols: &SymbolIndex<'_>,
    ) -> Self {
        let owner = ClassIdentity::from_node(node);
        let metadata = facts.classes.get(&owner);
        let type_visible = metadata
            .and_then(|class| class.declaration_visibility)
            .or(node.container_visibility)
            == Some(Visibility::Public);
        let exported = metadata.and_then(|class| class.exported) == Some(true);
        Self {
            owner,
            effects: Effects::bind(node, method, symbols),
            has_body: !node.body_unavailable,
            parameter_signature: method.and_then(|method| method.parameter_signature.clone()),
            name: operation_name(node).to_owned(),
            public: !node.body_unavailable
                && node.visibility == Some(Visibility::Public)
                && (type_visible || exported),
            referenced_types: method
                .map(|method| method.referenced_types.clone())
                .unwrap_or_default(),
            called_types: method
                .map(|method| method.called_types.clone())
                .unwrap_or_default(),
            parameter_types: method
                .map(|method| method.parameter_types.clone())
                .unwrap_or_default(),
            return_type: method.and_then(|method| method.return_type.clone()),
        }
    }
}

fn direct_calls(data: &GraphData, nodes: &BTreeMap<u32, &Node>) -> BTreeMap<u32, BTreeSet<u32>> {
    let mut calls = BTreeMap::<_, BTreeSet<_>>::new();
    for edge in data.edges.iter().filter(|edge| is_direct_call(edge)) {
        if nodes.get(&edge.from).zip(nodes.get(&edge.to)).is_some() {
            calls.entry(edge.from).or_default().insert(edge.to);
        }
    }
    calls
}

fn is_direct_call(edge: &Edge) -> bool {
    let kind = edge.classification();
    kind.kind == RelationshipKind::Call && kind.resolution == TargetResolution::Direct
}

type NameKey<'a> = (&'a str, &'a str, &'a str, &'a str);

fn name_key(node: &Node) -> NameKey<'_> {
    (
        &node.build,
        &node.project,
        &node.container,
        operation_name(node),
    )
}

fn name_counts<'a>(nodes: &BTreeMap<u32, &'a Node>) -> BTreeMap<NameKey<'a>, usize> {
    let mut counts = BTreeMap::new();
    for &node in nodes.values() {
        *counts.entry(name_key(node)).or_default() += 1;
    }
    counts
}

fn operation_name(node: &Node) -> &str {
    node.label
        .split_once('(')
        .map_or(&node.label, |(name, _)| name)
}

fn select_method<'a>(
    methods: &'a [ResolvedMethod],
    node: &Node,
    unique_name: bool,
) -> Option<&'a ResolvedMethod> {
    let native = native_signature(node);
    let mut exact = methods.iter().filter(|method| {
        method
            .symbol
            .as_deref()
            .is_some_and(|symbol| symbol == node.id || symbol == native)
    });
    if let Some(first) = exact.next() {
        return exact.next().is_none().then_some(first);
    }
    if !unique_name {
        return None;
    }
    let mut named = methods
        .iter()
        .filter(|method| method.name == operation_name(node));
    let first = named.next()?;
    named.next().is_none().then_some(first)
}

fn native_signature(node: &Node) -> Cow<'_, str> {
    if node.language == "java"
        && let Some((signature, result)) = node.signature.split_once(" -> ")
    {
        return Cow::Owned(format!("{signature}|{result}"));
    }
    if node.language == "typescript"
        && let Ok([language, _, _, semantic]) = serde_json::from_str::<[String; 4]>(&node.id)
        && language == node.language
    {
        return Cow::Owned(
            serde_json::to_string(&(&node.container, semantic)).expect("serializable method key"),
        );
    }
    Cow::Borrowed(&node.signature)
}

type Symbols<'a> = BTreeMap<(&'a str, &'a str), BTreeMap<Cow<'a, str>, BTreeSet<u32>>>;

struct SymbolIndex<'a>(Symbols<'a>);

impl<'a> SymbolIndex<'a> {
    fn new(nodes: &BTreeMap<u32, &'a Node>) -> Self {
        let mut symbols = Symbols::new();
        for (&index, &node) in nodes {
            let names = symbols.entry((&node.build, &node.language)).or_default();
            names
                .entry(Cow::Borrowed(&node.id))
                .or_default()
                .insert(index);
            // TypeScript display signatures omit declaration ownership.
            if matches!(node.language.as_str(), "java" | "csharp") && !node.signature.is_empty() {
                names
                    .entry(native_signature(node))
                    .or_default()
                    .insert(index);
            }
        }
        Self(symbols)
    }

    fn register_declaration(&mut self, index: u32, node: &'a Node, method: &'a ResolvedMethod) {
        if let Some(symbol) = method.symbol.as_deref() {
            self.0
                .entry((&node.build, &node.language))
                .or_default()
                .entry(Cow::Borrowed(symbol))
                .or_default()
                .insert(index);
        }
    }

    fn find(&self, source: &Node, target: &str) -> Option<u32> {
        let owners = self
            .0
            .get(&(source.build.as_str(), source.language.as_str()))?
            .get(target)?;
        (owners.len() == 1).then(|| *owners.first().expect("unique symbol owner"))
    }
}
