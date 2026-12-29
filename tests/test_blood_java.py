"""Only native builds expose incremental outcomes and changes during compiler consumption."""
import json
import os
from pathlib import Path
import shlex
import shutil
import subprocess
import tempfile
import unittest

from blood_saved_query import SavedQuery


FIXTURES = Path(__file__).resolve().parents[1] / 'fixtures'


def target(kind, root):
    return dict(kind=kind, path=str(root), label='fixture')


def copy_sources(name, destination):
    # A previous build in the checkout must never satisfy a cold assertion.
    source = FIXTURES / name
    for path in source.rglob('*'):
        relative = path.relative_to(source)
        if {'target', 'build', '.gradle'} & set(relative.parts):
            continue
        if path.name not in ('pom.xml', 'fixture.txt') and path.suffix not in ('.gradle', '.java'):
            continue
        out = destination / relative
        out.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(path, out)


def add(path, text):
    with path.open('a') as script:
        script.write(text)


def source_set(build, project, test=False):
    row, = [source for source in build['sources']
            if source['project'] == project and source['is_test'] is test]
    return row


def java_analysis(case, binary, build):
    request = dict(command='analyze', version=2, failure_version=2, project=str(case.project),
                   roots=[], infer_linked_roots=True, targets=[dict(build, language='java')])
    # EOF requests cancellation. Keep stdin open through publication and
    # drain the full fingerprint report without depending on pipe capacity.
    with tempfile.TemporaryFile(dir=case.root) as out, tempfile.TemporaryFile(dir=case.root) as err:
        with subprocess.Popen([binary, 'serve-once'], cwd=case.root, env=case.env,
                              stdin=subprocess.PIPE, stdout=out, stderr=err) as proc:
            try:
                proc.stdin.write(json.dumps(request).encode() + b'\n')
                proc.stdin.flush()
                proc.wait(timeout=360)
            finally:
                if proc.poll() is None:
                    proc.kill()
                    proc.wait()
        out.seek(0)
        err.seek(0)
        events = [json.loads(line) for line in out]
        case.assertEqual(proc.returncode, 0, (err.read(2000), events[-1:]))
    case.assertEqual(events[-1]['event'], 'complete')
    return events


class JavaPreparation(SavedQuery, unittest.TestCase):
    def setUp(self):
        super().setUp()
        self.env.update(CODECALLNAVIGATOR_RESOURCES=str(FIXTURES.parent),
                        CODECALLNAVIGATOR_GRAPH_LIBRARY=str(self.root / 'graphs'))
        self.log = self.root / 'native-commands'

    def wrapper(self, path, tool):
        # Record the actual requested goals outside watched project roots and
        # forward unchanged to the repository wrapper or native Maven launcher.
        path.write_text('#!/bin/sh\n'
                        'for goal in "$@"; do :; done\n'
                        f'echo "$goal" >> {shlex.quote(str(self.log))}\n'
                        f'exec {shlex.quote(str(tool))} "$@"\n')
        path.chmod(0o755)

    def prepare(self, *targets, failure=False):
        request = b'java-build:' + json.dumps(targets).encode()
        proc = subprocess.run([self.probe], input=request, cwd=self.root, env=self.env,
                              capture_output=True, timeout=360)
        self.assertEqual(proc.returncode, 0, proc.stderr[-4000:])
        result = json.loads(proc.stdout)
        if failure:
            self.assertTrue(result.get('error'), list(result))
            self.assertNotIn('builds', result)
            return result['error']
        self.assertNotIn('error', result, (result.get('error'), proc.stderr[-4000:]))
        self.assertEqual(len(result['builds']), len(targets))
        return result['builds'][0]

    def rust_inputs(self, build):
        events = java_analysis(self, self.reference, build)
        return {row['path'] for row in events[-1]['fingerprints']}

    def test_gradle_composite_and_consumed_changes(self):
        # A project dependency is owned by this build. A substituted composite
        # dependency is instead a compiler input supplied by the included build.
        root = self.project / 'main'
        copy_sources('gradle-regression', root)
        self.wrapper(root / 'gradlew', FIXTURES / 'gradle/gradlew')
        dependency = self.project / 'widget'
        widget = dependency / 'src/main/java/widget/Widget.java'
        widget.parent.mkdir(parents=True)
        widget.write_text('package widget; public class Widget { public static int value() { return 1; } }')
        (dependency / 'settings.gradle').write_text("rootProject.name = 'widget'\n")
        (dependency / 'build.gradle').write_text("plugins { id 'java-library' }\ngroup = 'fixture'\nversion = '1.0'\n")
        add(root / 'settings.gradle', "\nincludeBuild('../widget')\n")
        script = root / 'build.gradle'
        add(script, "\nproject(':app') { dependencies { implementation 'fixture:widget:1.0' } }\n")
        app = root / 'app'
        source = app / 'src/main/java/fixture/App.java'
        source.write_text(source.read_text().replace('Service.work();', 'Service.work(); widget.Widget.value();'))
        build = target('gradle', root)
        cold = self.prepare(build)
        self.assertEqual(set(cold['modules']), {str(app), str(root / 'library')})
        main = source_set(cold, 'fixture:app')
        test = source_set(cold, 'fixture:app', test=True)
        library = source_set(cold, 'fixture:library')
        # Gradle's java plugin resolves the project dependency via the library JAR.
        archive = str(root / 'library/build/libs/library.jar')
        self.assertIn(archive, library['classpath_aliases'])
        self.assertIn(archive, main['compile_classpath'])
        self.assertIn(archive, cold['inputs'])
        self.assertIn(main['class_dirs'][0], test['compile_classpath'])
        external, = [Path(p) for p in main['compile_classpath'] if Path(p).is_relative_to(dependency)]
        consumed = external if external.is_file() else external / 'widget/Widget.class'
        self.assertTrue(consumed.is_file())
        self.assertIn(str(consumed), cold['inputs'])
        self.assertNotIn(str(consumed), cold['outputs'])
        generated = app / 'build/generated/sources/fixture'
        self.assertIn(str(generated), main['generated_roots'])
        self.assertIn(str(generated / 'fixture/GeneratedThing.java'), cold['inputs'])
        self.assertIn(str(source), cold['watches'])
        compiled = app / 'build/classes/java/main/fixture/App.class'
        for path in [compiled, app / 'build/classes/java/test/fixture/AppTest.class']:
            self.assertTrue(path.is_file())
            self.assertIn(str(path), cold['outputs'])

        before = compiled.stat().st_mtime_ns
        warm = self.prepare(build)
        self.assertEqual(self.log.read_text().splitlines(),
                         ['codecallnavigatorExportMetadata', 'codecallnavigatorCompileAndExport'] * 2)
        self.assertEqual(compiled.stat().st_mtime_ns, before)
        self.assertTrue(warm['limit'], 'pre-existing output cannot prove fresh attribution')
        original = compiled.read_bytes()
        source.write_text(source.read_text().replace('overload', 'changed'))
        self.prepare(build)
        self.assertNotEqual(compiled.read_bytes(), original)
        self.assertFalse((root / 'tests-executed').exists())

        # Change equal-length bytes in a real JavaCompile action after javac
        # has read the source, preserving timestamps to defeat stat-only guards.
        add(script, """
project(':app') {
    tasks.named('compileJava') {
        doLast {
            def file = project.file('src/main/java/fixture/App.java')
            def time = java.nio.file.Files.getLastModifiedTime(file.toPath())
            file.setText(file.getText('UTF-8').replace('disconnected', 'disConnected'), 'UTF-8')
            java.nio.file.Files.setLastModifiedTime(file.toPath(), time)
        }
    }
}
""")
        before = source.stat()
        message = self.prepare(build, failure=True)
        self.assertIn(str(source), message)
        self.assertIn('changed', message.lower())
        self.assertIn('disConnected', source.read_text())
        self.assertEqual((source.stat().st_size, source.stat().st_mtime_ns), (before.st_size, before.st_mtime_ns))

    def test_maven_reactor_and_profiles(self):
        # The real reactor evaluates parent inputs, an external resource,
        # custom test output, generated code and an active-by-default module.
        copy_sources('maven', self.project)
        root = self.project / 'reactor'
        self.wrapper(self.project / 'mvnw', shutil.which('mvn', path=self.env['PATH']))
        app = root / 'app'
        library = self.project / 'library'
        profile = self.project / 'profile-library'
        inactive = self.project / 'inactive-library'
        build = target('maven', root)
        # Repeated antrun echo always refreshes mtime. Use the same timestamp-
        # preserving producer as the Rust warm-build acceptance fixture.
        pom = app / 'pom.xml'
        generated = 'target/generated-sources/fixture'
        template = app / 'GeneratedThing.template'
        template.write_text('package fixture; public class GeneratedThing { public static void generated() {} }')
        old = '<echo file="${project.build.directory}/generated-sources/fixture/fixture/GeneratedThing.java">'
        new = ('<copy file="${project.basedir}/GeneratedThing.template" '
               'tofile="${project.build.directory}/generated-sources/fixture/fixture/GeneratedThing.java" '
               'overwrite="true" preservelastmodified="true"/>')
        text = pom.read_text()
        echo = old + template.read_text() + '</echo>'
        self.assertIn(echo, text)
        pom.write_text(text.replace(echo, new))

        cold = self.prepare(build)
        self.assertEqual(set(cold['modules']), {str(root), str(app), str(library), str(profile)})
        main = source_set(cold, 'codecallnavigator.fixture:app')
        test = source_set(cold, 'codecallnavigator.fixture:app', test=True)
        self.assertIn(str(app / 'src/main-custom/java'), main['source_roots'])
        self.assertIn(str(app / generated), main['generated_roots'])
        self.assertIn(str(library / 'target/bytecode/main'), main['compile_classpath'])
        self.assertIn(str(app / 'target/bytecode/test'), test['class_dirs'])
        junit, = [jar for jar in test['compile_classpath'] if jar.endswith('/junit-4.13.2.jar')]
        self.assertNotIn(junit, main['compile_classpath'])
        resource = self.project / 'resources/fixture.txt'
        inputs = {str(self.project / 'parent/pom.xml'), str(resource), str(pom), junit,
                  str(profile / 'src/main/java/fixture/ProfileOnly.java'),
                  str(app / 'src/main-custom/java/fixture/App.java'),
                  str(app / 'src/test/java/fixture/AppTest.java'),
                  str(app / generated / 'fixture/GeneratedThing.java')}
        compiled = app / 'target/classes/fixture/GeneratedThing.class'
        outputs = {str(compiled), str(app / 'target/bytecode/test/fixture/AppTest.class'),
                   str(library / 'target/bytecode/main/fixture/Service.class')}
        self.assertFalse(inputs - set(cold['inputs']))
        self.assertFalse(outputs - set(cold['outputs']))
        self.assertTrue(all(Path(path).is_file() for path in outputs))
        before = compiled.stat().st_mtime_ns
        warm = self.prepare(build)
        self.assertEqual(self.log.read_text().splitlines(), ['validate', 'test-compile'] * 2)
        self.assertEqual(compiled.stat().st_mtime_ns, before)
        self.assertTrue(warm['limit'])
        self.assertFalse((app / 'tests-executed').exists())

        reference = self.rust_inputs(build)
        self.assertFalse((inputs | outputs) - reference)
        # Compare project-owned source and bytecode coverage, ignoring incidental
        # directory entries and runtime-specific files in the analyzer cache.
        def owned(paths):
            return {p for p in paths if Path(p).is_relative_to(self.project) and p.endswith(('.java', '.class'))}

        self.assertEqual(owned(reference), owned(warm['inputs'] + warm['outputs'] + warm['watches']))
        config = root / '.mvn/maven.config'
        config.parent.mkdir()
        config.write_text('-Pinactive\n')
        resource.write_text('changed reactor resource\n')
        changed = self.prepare(build)
        self.assertEqual(set(changed['modules']), {str(root), str(app), str(library), str(inactive)})
        self.assertIn(str(config), changed['inputs'])
        self.assertIn(str(inactive / 'src/main/java/fixture/Inactive.java'), changed['inputs'])
        self.assertEqual((app / 'target/classes/fixture.txt').read_bytes(), resource.read_bytes())
        self.assertFalse((app / 'tests-executed').exists())

    def test_missing_wrapper_tool(self):
        # A broken selected wrapper must not silently fall back to PATH Maven.
        copy_sources('maven', self.project)
        root = self.project / 'standalone'
        self.wrapper(root / 'mvnw', self.root / 'missing-maven-executable')
        first = self.project / 'reactor'
        self.wrapper(first / 'mvnw', shutil.which('mvn'))
        error = self.prepare(target('maven', first), target('maven', root), failure=True)
        self.assertIn('missing-maven-executable', error)
        self.assertEqual(self.log.read_text().splitlines(), ['validate', 'validate'])
        self.assertFalse((root / 'target').exists())
