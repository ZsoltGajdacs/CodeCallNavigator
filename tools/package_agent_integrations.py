#!/usr/bin/env python3
"""Validate canonical skills and build deterministic, self-contained host archives."""
import argparse
import json
from pathlib import Path
import re
import tempfile
import zipfile

ROOT = Path(__file__).resolve().parents[1]
HOSTS = ('claude-code', 'codex')
SKILLS = {
    'graph-context': (
        'Use CodeCallNavigator MCP tools to explore symbols, callers, callees, function flow, '
        'entry points and boundaries, or analyze a project on request.'
    ),
    'graph-change-impact': (
        'Use CodeCallNavigator MCP tools to compare graph snapshots and investigate '
        'the possible structural impact of source changes.'
    ),
}
METADATA = {
    'claude-code': ('.claude-plugin/plugin.json', '.claude-plugin/marketplace.json', '.mcp.json'),
    'codex': ('plugin.json', '.agents/plugins/marketplace.json', 'mcp.json'),
}
CODEX_LAUNCHER = 'launch-mcp'


def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def skill_path(skill):
    return f'skills/{skill}/SKILL.md'


def canonical(root, skill):
    path = root / 'integrations/shared' / f'{skill}.md'
    require(not any(part.is_symlink() for part in [path, path.parent, path.parent.parent]),
            'Canonical source cannot be a symlink')
    body = path.read_bytes()
    require(body.startswith(b'# ') and body.endswith(b'\n'),
            'Canonical skill body must have a title and final newline')
    return body


def wrapper(root, skill):
    header = f'---\nname: {skill}\ndescription: {SKILLS[skill]}\n---\n\n'
    return header.encode() + canonical(root, skill)


def allowed_files(host):
    files = {'README.md', *METADATA[host], *(skill_path(skill) for skill in SKILLS)}
    if host == 'codex':
        files.add(CODEX_LAUNCHER)
    return files


def read_reviewed_entry(source, path, allowed, directories):
    require(not path.is_symlink(), f'Source symlink is forbidden: {path}')
    relative = path.relative_to(source).as_posix()
    if path.is_dir():
        require(relative in directories, f'Unexpected source directory: {relative}')
        return None
    require(relative in allowed and path.is_file(), f'Unexpected source file: {relative}')
    return relative, path.read_bytes()


def source_files(root, host, missing_skills=False):
    source = root / 'integrations' / host
    require(source.is_dir(), f'Missing host source: {host}')
    require(not source.is_symlink() and not source.parent.is_symlink(),
            f'Host source cannot be a symlink: {host}')
    allowed = allowed_files(host)
    directories = {str(parent) for name in allowed for parent in Path(name).parents}
    files = {}
    for path in sorted(source.rglob('*')):
        entry = read_reviewed_entry(source, path, allowed, directories)
        if entry is not None:
            relative, data = entry
            files[relative] = data
    expected = allowed - ({skill_path(skill) for skill in SKILLS} if missing_skills else set())
    require(expected <= files.keys(), f'Missing reviewed files: {sorted(expected - files.keys())}')
    return files


def validate_manifest(host, value):
    require(isinstance(value, dict), 'Plugin manifest must be a JSON object')
    fields = {'name', 'version', 'description'}
    if host == 'codex':
        fields.update({'$schema', 'extensions'})
        require(value.get('$schema') == 'https://agent-plugins.org/schemas/1.0.0/plugin.schema.json',
                'Unsupported Codex manifest schema')
        require(value.get('extensions') == {'com.openai': {'requires_local_executor': True}},
                'Codex manifest must require only the local executor extension')
        require(value['extensions']['com.openai']['requires_local_executor'] is True,
                'Codex local executor setting must be boolean true')
    require(set(value) == fields, 'Unexpected plugin manifest fields')
    require(value.get('name') == 'codecallnavigator', 'Unexpected plugin identity')
    version = value.get('version')
    require(isinstance(version, str) and re.fullmatch(r'\d+\.\d+\.\d+', version),
            'Invalid plugin version')
    require(isinstance(value.get('description'), str) and value['description'].strip(),
            'Plugin description is required')


def validate_catalog(host, value):
    plugin = {'name': 'codecallnavigator', 'source': './'}
    expected = {'name': 'codecallnavigator-local', 'owner': {'name': 'CodeCallNavigator'},
                'plugins': [plugin]}
    if host == 'codex':
        plugin['source'] = {'source': 'local', 'path': './'}
        plugin['policy'] = {'installation': 'AVAILABLE', 'authentication': 'ON_USE'}
        plugin['category'] = 'Developer Tools'
        expected.pop('owner')
    require(value == expected, 'Unexpected catalog: one self-root plugin is required')


def validate_mcp(host, value):
    server = {
        'type': 'stdio',
        'command': '@CCNAVIGATOR_MCP@',
        'args': ['--engine', '@CCNAVIGATOR_CLI@'],
    }
    expected = {'mcpServers': {'codecallnavigator': server}}
    if host == 'codex':
        expected['$schema'] = 'https://agent-plugins.org/schemas/1.0.0/mcp.schema.json'
        server.update(command=f'./{CODEX_LAUNCHER}', args=['@CCNAVIGATOR_MCP@', '@CCNAVIGATOR_CLI@'])
    require(value == expected, f'Unexpected {host} MCP launch template')


def reviewed_files(root, host, missing_skills=False):
    files = source_files(root, host, missing_skills)
    manifest, catalog, mcp = METADATA[host]
    validate_manifest(host, json.loads(files[manifest]))
    validate_catalog(host, json.loads(files[catalog]))
    validate_mcp(host, json.loads(files[mcp]))
    return files


def validate(root, host):
    files = reviewed_files(root, host)
    for skill in SKILLS:
        require(files[skill_path(skill)] == wrapper(root, skill),
                f'Canonical skill drift in {host}/{skill}. Use --sync to regenerate it.')
    return files


def synchronize(root, host):
    reviewed_files(root, host, missing_skills=True)
    skill_files = {skill_path(skill): wrapper(root, skill) for skill in SKILLS}
    for relative, content in skill_files.items():
        path = root / 'integrations' / host / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(content)


def write_archive(files, destination, name):
    plugin = destination / name
    plugin.mkdir()
    with zipfile.ZipFile(destination / f'{name}.zip', 'w', compression=zipfile.ZIP_DEFLATED) as archive:
        for relative, data in sorted(files.items()):
            path = plugin / relative
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)
            mode = 0o755 if relative == CODEX_LAUNCHER else 0o644
            path.chmod(mode)
            entry = zipfile.ZipInfo(f'{name}/{relative}', date_time=(1980, 1, 1, 0, 0, 0))
            entry.create_system = 3
            entry.external_attr = (0o100000 | mode) << 16
            entry.compress_type = zipfile.ZIP_DEFLATED
            archive.writestr(entry, data)


def build(root, hosts, output):
    require(not output.exists() and not output.is_symlink(), f'Output already exists: {output}')
    sources = {host: validate(root, host) for host in hosts}
    license_path = root / 'LICENSE'
    require(license_path.is_file() and not license_path.is_symlink(), 'LICENSE must be a regular file')
    license_bytes = license_path.read_bytes()
    output.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix='.agent-integrations-', dir=output.parent) as temporary:
        staging = Path(temporary)
        for host, files in sources.items():
            write_archive(files | {'LICENSE': license_bytes}, staging, f'codecallnavigator-{host}')
        require(not output.exists() and not output.is_symlink(), f'Output already exists: {output}')
        staging.rename(output)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--host', choices=[*HOSTS, 'all'], default='all')
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument('--check', action='store_true', help='Read-only source/drift validation')
    modes.add_argument('--sync', action='store_true', help='Regenerate only host skill wrappers')
    parser.add_argument('--output', type=Path, help='New output root for plugin directories and ZIPs')
    args = parser.parse_args()
    hosts = list(HOSTS) if args.host == 'all' else [args.host]
    require(args.output is None if args.check or args.sync else args.output is not None,
            '--output is required only for a build')
    if args.check or args.sync:
        operation = synchronize if args.sync else validate
        for host in hosts:
            operation(ROOT, host)
    else:
        build(ROOT, hosts, args.output)
    print(f'Agent integration {"sync" if args.sync else "check" if args.check else "build"} passed: {", ".join(hosts)}')


if __name__ == '__main__':
    try:
        main()
    except (OSError, ValueError, RuntimeError) as error:
        raise SystemExit(f'Agent integration packaging failed: {error}') from error
