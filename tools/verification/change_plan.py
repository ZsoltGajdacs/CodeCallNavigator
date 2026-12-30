"""Compose deterministic policy selections through the existing stage builders."""
from dataclasses import dataclass, replace
import sys

from verification.blood_consumers import consumer_rows, mcp_consumer_rows, installed_rows
from verification.checks import static_steps
from verification.inventory import SUITES
from verification.runner import Step
from verification.suite_prerequisites import requirements_for
from verification.suites import category_steps

PACKAGES = {'ui': 'codecallnavigator', 'core': 'codecallnavigator-core',
            'engine': 'codecallnavigator-engine', 'mcp': 'codecallnavigator-mcp'}


def selected_rows(inventory, decision):
    pairs = set(decision.pairs)
    return {key: sorted((row for row in inventory[key] if (row['category'], row['component']) in pairs),
                        key=lambda row: row['id']) for key in ('tests', 'gates')}


def rust_check_steps(legacy, args, output, packages):
    steps = legacy.check_steps(args, output)
    for step in steps:
        if step.name in ('cargo-check', 'clippy'):
            at = step.command.index('--workspace')
            step.command[at:at + 1] = [part for package in packages for part in ('-p', package)]
    return steps


@dataclass(frozen=True)
class ChangePlan:
    settings: object
    revision: str
    changes: list
    policy: dict
    decision: object
    inventory: dict

    @property
    def paths(self):
        return sorted({change.path for change in self.changes})


def category_plan(legacy, context, output):
    selected = selected_rows(context.inventory, context.decision)
    steps = []
    for category in SUITES:
        components = tuple(sorted({row['component'] for rows in selected.values() for row in rows
                                   if row['category'] == category}))
        if components:
            steps.extend(category_steps(legacy.ROOT, category, output,
                                        replace(context.settings, component=components)))
    return steps


def rust_packages(context, paths):
    if not any(path.endswith('.rs') for path in paths):
        return []
    return sorted({PACKAGES[component] for _, component in context.decision.pairs
                   if component in PACKAGES})


def selected_prerequisite_step(root, context):
    command = [sys.executable, str(root / 'tools/verification/suite_prerequisites.py'), '--root', str(root)]
    for category, component in context.decision.pairs:
        command.extend(['--selection', f'{category}/{component}'])
    if context.settings.profile_source:
        command.extend(['--profile-source', str(context.settings.profile_source)])
    return Step('prerequisites', command, 180)


def focused_steps(legacy, context, output, paths):
    args = context.settings
    steps = static_steps(legacy.ROOT, paths, args.base, sys.executable)
    if context.decision.pairs:
        steps.insert(0, selected_prerequisite_step(legacy.ROOT, context))
    packages = rust_packages(context, paths)
    if packages:
        steps.extend(rust_check_steps(legacy, args, output, packages))
    categories = replace(context, settings=replace(args, suite_preflight=False))
    steps.extend(category_plan(legacy, categories, output))
    for step in steps:
        step.environment = legacy.environment(legacy.ROOT, output) | step.environment
    return steps


def cloud_decision(context):
    """Always exercise the Blood workspace, even on a clean cloud checkout."""
    categories = {'unit'} if context.settings.phase == 'cloud-unit' else {'unit', 'integration'}
    rows = context.inventory['tests'] + context.inventory['gates']
    pairs = {(row['category'], row['component']) for row in rows
             if row['component'].startswith('blood-') and row['category'] in categories}
    return replace(context.decision, full=False, pairs=tuple(sorted(pairs)))


def development_decision(context):
    if context.settings.phase.startswith('cloud'):
        return cloud_decision(context)
    unit_components = {row['component'] for row in context.inventory['tests']
                       if row['category'] == 'unit'}
    pairs = tuple(pair for pair in context.decision.pairs
                  if pair[0] == 'unit' and pair[1] in unit_components)
    return replace(context.decision, full=False, pairs=pairs)


def development_steps(legacy, context, output):
    settings = replace(context.settings, profile_source=None)
    active = replace(context, decision=development_decision(context), settings=settings)
    steps = category_plan(legacy, active, output)
    for step in steps:
        step.environment = legacy.environment(legacy.ROOT, output) | step.environment
    return steps


def desktop_gates(context):
    # A Rust-only run leaves a packaged app but never builds the Blood
    # probe. Use the same comparison base to include its deferred gate.
    native = context.decision.full or ('acceptance', 'native-ui') in context.decision.pairs
    gates = [gate for gate in context.inventory['gates'] if gate.get('requires_desktop')
             and (native or gate['component'] != 'native-ui')]
    if not gates or any(gate['category'] != 'acceptance' for gate in gates):
        raise ValueError('Expected windowed acceptance gates in the verification inventory')
    return gates


def build_steps(legacy, context, output):
    if getattr(context.settings, 'desktop_only', False):
        components = tuple(sorted({gate['component'] for gate in desktop_gates(context)}))
        steps = category_steps(legacy.ROOT, 'acceptance', output,
                               replace(context.settings, component=components))
        for step in steps:
            step.environment = legacy.environment(legacy.ROOT, output) | step.environment
        return steps
    if context.settings.phase != 'final':
        return development_steps(legacy, context, output)
    # Vendor edits select full, but upstream files must never be formatted.
    paths = [path for path in context.paths if not path.startswith('vendor/')]
    if context.decision.full:
        return legacy.plan(replace(context.settings, mode='full'), paths, output)
    if not context.paths:
        return []
    return focused_steps(legacy, context, output, paths)


def report_scope(context):
    if getattr(context.settings, 'desktop_only', False):
        return 'desktop-only'
    if context.settings and context.settings.phase.startswith('cloud'):
        return context.settings.phase
    if context.decision.full:
        return 'full'
    if context.decision.pairs:
        return 'focused'
    return 'static' if context.changes else 'empty'


def row_ids(rows):
    return sorted(row['id'] for row in rows)


def excluded_ids(rows, identities):
    chosen = set(identities)
    return row_ids(row for row in rows if row['id'] not in chosen)


def selected_identities(inventory, decision, cloud=False):
    selected = selected_rows(inventory, decision)
    ids = {key: row_ids(rows) for key, rows in selected.items()}
    excluded = {key: excluded_ids(inventory[key], ids[key]) for key in ids}
    consumers = consumer_rows(inventory['tests'], selected['tests'], cloud)
    mcp = mcp_consumer_rows(inventory['tests'], selected['tests'], cloud)
    return dict(selected=ids, excluded_by_policy=excluded, blood_consumers=row_ids(consumers),
                blood_mcp_consumers=row_ids(mcp), blood_installed_mcp=row_ids(installed_rows(mcp)),
                requirements=sorted(requirements_for(selected['tests'] + consumers + mcp, selected['gates'])))


def final_check_groups(context):
    if not context.changes:
        return []
    if context.decision.full:
        return ['static', 'full prerequisites and bootstrap', 'Rust checks', 'full cleanup']
    groups = ['static']
    if rust_packages(context, context.paths):
        groups.append('Rust checks')
    return groups


def development_selection(context):
    active = development_decision(context)
    planned = selected_identities(context.inventory, context.decision)
    actual = selected_identities(context.inventory, active, context.settings.phase.startswith('cloud'))
    deferred = {kind: sorted(set(identities) - set(actual['selected'][kind]))
                for kind, identities in planned['selected'].items()}
    deferred['checks'] = final_check_groups(context)
    if planned['blood_consumers']:
        deferred['blood_consumers'] = planned['blood_consumers']
    if planned['blood_mcp_consumers']:
        deferred['blood_mcp_consumers'] = planned['blood_mcp_consumers']
        deferred['blood_installed_mcp'] = planned['blood_installed_mcp']
    labels = dict(phase=context.settings.phase, deferred_until_final=deferred,
                  final_verification_required=True)
    if context.settings.phase == 'development':
        actual['excluded_by_policy'] = planned['excluded_by_policy']
    return active.pairs, actual | labels


def plan_selection(context):
    if getattr(context.settings, 'desktop_only', False):
        gates = desktop_gates(context)
        pairs = sorted({(gate['category'], gate['component']) for gate in gates})
        ids = dict(tests=[], gates=row_ids(gates))
        excluded = {key: excluded_ids(context.inventory[key], ids[key]) for key in ids}
        return pairs, dict(selected=ids, excluded_by_policy=excluded, blood_consumers=[], blood_mcp_consumers=[], blood_installed_mcp=[],
                           requirements=sorted(requirements_for([], gates, desktop_only=True)),
                           phase='desktop-only', final_verification_required=True)
    if context.settings.phase != 'final':
        return development_selection(context)
    return context.decision.pairs, selected_identities(context.inventory, context.decision)


def report_plan(context, steps):
    pairs, selection = plan_selection(context)
    return dict(version=1, policy_version=context.policy['version'], base=context.settings.base,
                resolved_base=context.revision, scope=report_scope(context),
                changes=[dict(path=c.path, status=c.status, origin=c.origin) for c in context.changes],
                matches=list(context.decision.matches),
                selections=[dict(category=c, component=p) for c, p in pairs],
                **selection,
                stages=[dict(name=s.name, command=s.command, environment=s.environment,
                             timeout=s.timeout, always=s.always,
                             requires_desktop=s.requires_desktop) for s in steps])
