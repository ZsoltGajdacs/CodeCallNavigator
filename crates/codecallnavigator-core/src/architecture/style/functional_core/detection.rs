use super::{Role, evaluation};
use crate::{
    architecture::style::{
        AutoAssessment, Evidence,
        operations::{Operation, Operations},
        rules::{Evaluation, resolved_dependencies},
    },
    model::GraphData,
    search::ClassIdentity,
};
use std::collections::{BTreeMap, BTreeSet};

pub(in crate::architecture::style) fn applicable(graph: &GraphData) -> bool {
    let mut production = graph
        .nodes
        .iter()
        .filter(|node| !node.is_test && !node.is_generated);
    production
        .next()
        .is_some_and(|node| node.language == "csharp")
        && production.all(|node| node.language == "csharp")
}

pub(in crate::architecture::style) fn evaluate(
    facts: &Evidence,
    operations: &Operations,
) -> Evaluation {
    let incoming = Incoming::new(operations);
    let safe = deterministic_operations(operations, &incoming);
    let witnesses = Witnesses::collect(operations, &safe, &incoming);
    let roles = witnesses.roles(operations, &safe);
    let mut assessment = witnesses.assessment(operations);
    assessment.violations = resolved_dependencies(facts, operations)
        .into_iter()
        .filter(|link| {
            roles.get(&link.from) == Some(&Role::Core) && roles.get(&link.to) == Some(&Role::Shell)
        })
        .map(|link| format!("{} → {}", link.from.container, link.to.container))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .take(12)
        .collect();
    assessment.qualification = assessment
        .eligible()
        .then(|| "Verified within the supported C# analysis".into());
    let mut evaluation = evaluation(facts, &roles, assessment.signature_complete);
    evaluation.candidate.auto_assessment = Some(assessment);
    evaluation
}

fn deterministic_operations(operations: &Operations, incoming: &Incoming) -> BTreeSet<u32> {
    let mut pending: BTreeMap<_, _> = operations
        .operations
        .iter()
        .filter_map(|(&id, operation)| {
            let effects = operation.effects.as_ref()?;
            (effects.complete() && effects.known.is_empty()).then_some((id, effects.calls.len()))
        })
        .collect();
    let mut ready: Vec<_> = pending
        .iter()
        .filter_map(|(&id, &count)| (count == 0).then_some(id))
        .collect();

    // A caller becomes deterministic after all its callees are established.
    // Unknown operations, known effects, and recursive components never enter ready.
    let mut safe = BTreeSet::new();
    while let Some(id) = ready.pop() {
        safe.insert(id);
        for caller in incoming.callers(id) {
            if let Some(count) = pending.get_mut(caller) {
                *count -= 1;
                ready.extend((*count == 0).then_some(*caller));
            }
        }
    }
    safe
}

struct Incoming(BTreeMap<u32, Vec<u32>>);

impl Incoming {
    fn new(operations: &Operations) -> Self {
        let mut incoming = BTreeMap::<_, Vec<_>>::new();
        for (&caller, operation) in &operations.operations {
            if let Some(effects) = &operation.effects {
                for &callee in &effects.calls {
                    incoming.entry(callee).or_default().push(caller);
                }
            }
        }
        Self(incoming)
    }

    fn callers(&self, id: u32) -> &[u32] {
        self.0.get(&id).map_or(&[], Vec::as_slice)
    }

    fn ancestors(&self, operations: &Operations, start: u32) -> BTreeSet<u32> {
        let mut seen = BTreeSet::new();
        let mut pending = vec![start];
        while let Some(id) = pending.pop() {
            if seen.insert(id) {
                pending.extend(self.callers(id).iter().copied().filter(|id| {
                    operations.operations[id]
                        .effects
                        .as_ref()
                        .is_some_and(|effects| effects.complete())
                }));
            }
        }
        seen
    }
}

struct Witnesses {
    pairs: Vec<(u32, u32)>,
    covered: BTreeSet<u32>,
    shell: BTreeSet<u32>,
}

impl Witnesses {
    fn collect(operations: &Operations, safe: &BTreeSet<u32>, incoming: &Incoming) -> Self {
        let unsafe_owners: BTreeSet<_> = operations
            .operations
            .iter()
            .filter_map(|(id, op)| (!safe.contains(id)).then_some(&op.owner))
            .collect();
        let mut result = Self {
            pairs: Vec::new(),
            covered: BTreeSet::new(),
            shell: BTreeSet::new(),
        };
        for &id in &operations.order {
            let operation = &operations.operations[&id];
            let Some(effects) = operation.effects.as_ref() else {
                continue;
            };
            if !effects.complete() || effects.known.is_empty() {
                continue;
            }
            let candidates: Vec<_> = effects
                .submitted
                .iter()
                .copied()
                .filter(|decision| {
                    let owner = &operations.operations[decision].owner;
                    owner != &operation.owner && !unsafe_owners.contains(owner)
                })
                .collect();
            if candidates.is_empty() {
                continue;
            }
            let ancestors = incoming.ancestors(operations, id);
            let coverage: BTreeSet<_> = ancestors
                .intersection(&operations.entries)
                .copied()
                .collect();
            if coverage.is_empty() {
                continue;
            }
            result.covered.extend(coverage);
            result.shell.extend(ancestors);
            result
                .pairs
                .extend(candidates.into_iter().map(|decision| (id, decision)));
        }
        result
    }

    fn roles(
        &self,
        operations: &Operations,
        safe: &BTreeSet<u32>,
    ) -> BTreeMap<ClassIdentity, Role> {
        let mut roles = BTreeMap::new();
        let unsafe_owners: BTreeSet<_> = operations
            .operations
            .iter()
            .filter_map(|(id, operation)| (!safe.contains(id)).then_some(&operation.owner))
            .collect();
        let mut pending = self.pairs.iter().map(|&(_, core)| core).collect::<Vec<_>>();
        let mut visited = BTreeSet::new();
        while let Some(id) = pending.pop() {
            if visited.insert(id) {
                let operation = &operations.operations[&id];
                if !unsafe_owners.contains(&operation.owner) {
                    roles.insert(operation.owner.clone(), Role::Core);
                }
                if let Some(effects) = &operation.effects {
                    pending.extend(&effects.calls);
                }
            }
        }
        for id in &self.shell {
            roles.insert(operations.operations[id].owner.clone(), Role::Shell);
        }
        roles
    }

    fn assessment(&self, operations: &Operations) -> AutoAssessment {
        let distinct_owners = |ids: &BTreeSet<u32>| {
            ids.iter()
                .map(|id| &operations.operations[id].owner)
                .collect::<BTreeSet<_>>()
                .len()
        };
        let mut missing = effect_gaps(operations);
        if self.pairs.is_empty() {
            missing.insert(0, "A recognized entry must reach a shell operation that submits a deterministic core result to a known effect.".into());
        }
        let covered_entries = distinct_owners(&self.covered);
        let total_entries = distinct_owners(&operations.entries);
        if covered_entries < total_entries.div_ceil(2) {
            missing.push(
                "Fewer than half of the recognized entry classes reach the qualifying pattern."
                    .into(),
            );
        }
        AutoAssessment {
            signature_complete: !self.pairs.is_empty(),
            covered_entries,
            total_entries,
            missing,
            observations: self
                .pairs
                .iter()
                .take(12)
                .map(|&(shell, core)| {
                    let shell = &operations.operations[&shell];
                    let effects = shell.effects.as_ref().expect("witness has effects");
                    let sites = effects.known.iter()
                        .map(|site| format!("{} ({}:{})", site.reason, site.line, site.column))
                        .collect::<Vec<_>>().join(" ");
                    format!(
                        "{} passes the result of {} to a known effect sink. Observed effects in the shell operation: {sites}",
                        label(shell), label(&operations.operations[&core])
                    )
                })
                .collect(),
            ..AutoAssessment::default()
        }
    }
}

fn effect_gaps(operations: &Operations) -> Vec<String> {
    if !operations
        .operations
        .values()
        .any(|operation| operation.effects.is_some())
    {
        return vec![
            "No saved C# effect facts. Refresh analysis with a compatible C# analyzer.".into(),
        ];
    }
    operations
        .order
        .iter()
        .filter_map(|id| {
            let operation = &operations.operations[id];
            let effects = operation.effects.as_ref()?;
            if let Some(site) = effects.unknown.first() {
                return Some(format!(
                    "{} {}:{}: {}",
                    label(operation),
                    site.line,
                    site.column,
                    site.reason
                ));
            }
            effects.unresolved_call.then(|| {
                format!(
                    "{} has a project call with no unique saved target.",
                    label(operation)
                )
            })
        })
        .take(12)
        .collect()
}

fn label(operation: &Operation) -> String {
    format!("{}.{}", operation.owner.container, operation.name)
}
