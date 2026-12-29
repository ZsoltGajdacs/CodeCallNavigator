#!/usr/bin/env python3
"""Fail before compilation on prerequisites of the exact selected category."""
import argparse
import os
from pathlib import Path
import platform
import re
import shutil
import sys

if not __package__:
    sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from verification import prerequisites as shared
from verification.blood_consumers import consumer_rows, mcp_consumer_rows
from verification.cleanup import lsof_path
from verification.graphviz import locked_version
from verification.inventory import COMPONENTS, SUITES, load_gates, selected, validate_inventory


def requirements_for(rows, gates, *, desktop_only=False):
    requirements = {requirement for row in [*rows, *gates] for requirement in row['requirements']}
    if desktop_only:
        # Retry an existing bundle without requiring its build toolchains.
        requirements.discard('packaged')
        requirements.add('existing-app')
    if 'packaged' in requirements:
        # The independently installed CLI package contains all analyzer
        # resource sets, even when its consumer is an MCP-only journey.
        requirements.update(('java', 'dotnet', 'typescript'))
    if 'java' in requirements:
        requirements.add('gradle')
    if 'typescript' in requirements:
        requirements.add('node')
    return requirements


def tools_for(requirements, runners):
    # Even a Python-only category creates an owned scratch workspace to clean.
    tools = {lsof_path()}
    if 'binary-inspection' in requirements:
        tools.add('otool' if sys.platform == 'darwin' else 'readelf')
    mapping = {'blood': ('blood',), 'git': ('git',), 'node': ('node',), 'dotnet': ('dotnet',),
               'java': ('java', 'javac'), 'jdk': ('java', 'javac'), 'maven': ('mvn',), 'graphviz': ('dot',),
               'process-table': ('/bin/ps',),
               'native': ('/usr/sbin/screencapture', '/usr/bin/osascript'),
               'packaged': ('codesign', 'otool', 'install_name_tool'),
               'rust-reference': ('cargo', 'rustc'), 'rust-analyzer': ('cargo', 'rustc')}
    for requirement in requirements:
        tools.update(mapping.get(requirement, ()))
    if 'rust' in runners or requirements.intersection({'release', 'packaged', 'cli'}):
        tools.update(('cargo', 'rustc'))
    if 'node' in runners:
        tools.add('node')
    return tools


def node_supported(output):
    match = re.match(r'v?(\d+)\.', output.strip())
    return match is not None and int(match.group(1)) >= 24


def version_checks(root, requirements):
    if 'jdk' in requirements:
        requirements = requirements | {'java'}
    specifications = {
        'node': (['node', '--version'], node_supported, 'Node 24+'),
        'dotnet': (['dotnet', '--list-sdks'], shared.dotnet_supported, '.NET SDK 11'),
        'java': (['java', '-version'], lambda text: 'version "25' in text, 'JDK 25'),
        'maven': (['mvn', '--version'], shared.maven_supported, 'Maven 3.9+/4'),
    }
    if 'graphviz' in requirements:
        expected = locked_version(root)
        specifications['graphviz'] = (['dot', '-V'], lambda text: shared.graphviz_supported(text, expected), f'Graphviz {expected}')
    errors = []
    for requirement in sorted(requirements.intersection(specifications)):
        command, matches, hint = specifications[requirement]
        errors.extend(shared.checked(lambda: shared.require_version(command, matches, hint)))
    return errors


def gradle_problems(root):
    if (root / 'fixtures/gradle/gradlew').is_file():
        return []
    return ['Missing fixtures/gradle/gradlew']


def configured_problems(root, requirements, profile_source, environment):
    """Check only selected resource boundaries."""
    checks = {'typescript': lambda: shared.typescript_problems(environment),
              'gradle': lambda: gradle_problems(root),
              'profile': lambda: shared.profile_problems(profile_source)}
    return [error for requirement in sorted(requirements.intersection(checks))
            for error in shared.checked(checks[requirement])]


def native_problems(requirements):
    if 'native' not in requirements:
        return []
    if (platform.system(), platform.machine()) == ('Darwin', 'arm64'):
        return []
    return ['Native verification requires Apple Silicon macOS with Metal/display access; no screen permission is requested by preflight']


def missing_tools(tools):
    return [f'Missing executable: {tool}' for tool in sorted(tools) if not shutil.which(tool)]


def problems(root, rows, gates, profile_source=None, *, desktop_only=False):
    root = Path(root)
    requirements = requirements_for(rows, gates, desktop_only=desktop_only)
    runners = {row['runner'] for row in rows}
    if 'node' in runners:
        requirements.add('node')
    errors = missing_tools(tools_for(requirements, runners))
    errors.extend(shared.checked(lambda: version_checks(root, requirements)))
    errors.extend(shared.checked(lambda: configured_problems(root, requirements, profile_source, os.environ)))
    errors.extend(native_problems(requirements))
    if 'python' in runners:
        errors.extend(shared.checked(lambda: shared.python_problems(root)))
    return errors


def selected_inputs(root, args):
    tests, gates = validate_inventory(root), load_gates(root)
    if args.suite:
        chosen, gates = (selected(rows, args.suite, args.component, not args.ordinary) for rows in (tests, gates))
    else:
        pairs = set(args.selection)
        chosen, gates = ([row for row in rows if f"{row['category']}/{row['component']}" in pairs]
                         for rows in (tests, gates))
    if getattr(args, 'desktop_only', False):
        return [], [gate for gate in gates if gate.get('requires_desktop')]
    return chosen + consumer_rows(tests, chosen, args.cloud) + mcp_consumer_rows(tests, chosen, args.cloud), gates


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--root', type=Path, required=True)
    scope = parser.add_mutually_exclusive_group(required=True)
    scope.add_argument('--suite', choices=SUITES)
    scope.add_argument('--selection', action='append',
                       choices=[f'{suite}/{component}' for suite in SUITES for component in COMPONENTS])
    parser.add_argument('--component', choices=COMPONENTS, action='append')
    parser.add_argument('--desktop-only', action='store_true')
    parser.add_argument('--cloud', action='store_true')
    parser.add_argument('--ordinary', action='store_true')
    parser.add_argument('--profile-source', type=Path, default=os.environ.get('CODECALLNAVIGATOR_VERIFY_PROFILE_SOURCE'))
    args = parser.parse_args()
    try:
        rows, gates = selected_inputs(args.root, args)
        errors = problems(args.root, rows, gates, args.profile_source, desktop_only=args.desktop_only)
        if args.desktop_only and not (args.root / 'dist/CodeCallNavigator.app/Contents/MacOS/CodeCallNavigator').is_file():
            errors.append('Desktop retry needs an existing dist/CodeCallNavigator.app from the revision under test')
    except (OSError, ValueError, KeyError) as error:
        errors = [str(error)]
    if errors:
        print('Selected suite prerequisites are incomplete:\n- ' + '\n- '.join(errors))
        return 1
    print('Selected suite requirements are available; native screen permissions are not proven by preflight.')
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
