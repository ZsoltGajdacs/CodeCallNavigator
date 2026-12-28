"""Only a relocated executable can prove self discovery and checks on actual analyzer bytes."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[1]
LOCK = 'analyzers.lock.json'
PATCH = 'patches/callatlas-assembly-identity.patch'
TYPESCRIPT = 'typescript/analyze.js'
GRADLE = 'gradle-metadata.gradle'


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def assets(directory):
    return {str(path.relative_to(directory)): digest(path)
            for path in directory.rglob('*') if path.is_file()}


class ResourceDiscovery(unittest.TestCase):
    def setUp(self):
        workspace = tempfile.TemporaryDirectory()
        self.addCleanup(workspace.cleanup)
        self.root = Path(workspace.name).resolve()
        self.probe = Path(os.environ['CARGO_TARGET_DIR']).resolve() / 'cold/probe'
        self.dev = self.root / 'development'
        self.dev.mkdir()
        (self.dev / 'tools').mkdir()
        (self.dev / 'patches').mkdir()
        for name in (LOCK, PATCH, 'tools/' + GRADLE):
            shutil.copyfile(ROOT / name, self.dev / name)
        shutil.copytree(ROOT / 'tools/typescript', self.dev / 'tools/typescript')
        self.pins = assets(self.dev)

    def invoke(self, name, expected=None, override=None):
        env = dict(os.environ)
        env.pop('CODECALLNAVIGATOR_RESOURCES', None)
        env.pop('CODECALLNAVIGATOR_RUST_WORKER', None)
        if override is not None:
            env['CODECALLNAVIGATOR_RESOURCES'] = str(override)
        request = dict(repository=str(self.dev), checksums=self.pins, name=name)
        result = subprocess.run([self.probe], input='resources:' + json.dumps(request),
                                env=env, cwd=self.root, text=True, capture_output=True, timeout=30)
        self.assertEqual(result.returncode, 2 if expected is None else 0, result.stderr)
        self.assertEqual(result.stdout, '' if expected is None else str(expected))

    def relocate(self, app=False):
        original = self.root / 'stage'
        base = original / 'Contents' if app else original
        resources = base / 'Resources'
        executable = Path('Contents/MacOS/probe' if app else 'bin/probe')
        (original / executable).parent.mkdir(parents=True)
        shutil.copy2(self.probe, original / executable)
        shutil.copytree(self.dev / 'tools', resources / 'analyzers')
        shutil.copyfile(self.dev / LOCK, resources / LOCK)
        manifest = json.dumps({'source': {}, 'files': assets(base)})
        destination = self.root / ('Moved Engine.app' if app else 'Moved Engine')
        if app:
            Path(str(destination) + '.build.json').write_text(manifest)
        else:
            (resources / 'BUILD_SOURCE.json').write_text(manifest)
        original.rename(destination)
        self.probe = destination / executable
        return self.probe.parent.parent / 'Resources'

    def test_development_lock_and_patch(self):
        self.invoke('typescript', self.dev / 'tools' / TYPESCRIPT)
        self.invoke('gradle', self.dev / 'tools' / GRADLE)
        self.invoke('callatlas')
        (self.dev / PATCH).write_bytes(b'changed')
        self.invoke('typescript')
        shutil.copyfile(ROOT / PATCH, self.dev / PATCH)
        (self.dev / 'tools' / GRADLE).write_bytes(b'changed')
        self.invoke('gradle')
        (self.dev / LOCK).write_bytes(b'{}')
        self.invoke('typescript')

    def test_relocated_package_and_overrides(self):
        package = self.relocate()
        self.invoke('typescript', package / 'analyzers' / TYPESCRIPT)
        self.invoke('gradle', self.dev / 'tools' / GRADLE, self.dev)
        self.invoke('gradle', override=self.root / 'missing')
        self.invoke('gradle', override=self.dev / LOCK)
        manifest = package / 'BUILD_SOURCE.json'
        modified = json.loads(manifest.read_text())
        modified['files']['Resources/analyzers/../../outside'] = '0' * 64
        manifest.write_text(json.dumps(modified))
        self.invoke('gradle')
        manifest.unlink()
        self.invoke('gradle')

    def test_rejects_modified_and_escaping_resources(self):
        package = self.relocate(app=True)
        script = package / 'analyzers' / TYPESCRIPT
        self.invoke('typescript', script)
        helper = script.with_name('worker.js')
        helper.write_bytes(b'changed')
        self.invoke('typescript')
        helper.unlink()
        self.invoke('typescript')
        helper.symlink_to(self.dev / 'tools/typescript/worker.js')
        self.invoke('typescript')
        helper.unlink()
        shutil.copyfile(self.dev / 'tools/typescript/worker.js', helper)
        script.with_name('unlisted.js').write_bytes(b'')
        self.invoke('typescript')
