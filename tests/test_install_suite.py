"""Check the bundle installer's archive handoff and owned marketplace paths."""

import hashlib
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))

import install_suite
import package_agent_integrations


class InstallerTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory(prefix="suite-install-test-")
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)

    def test_verified_download_rejects_missing_or_corrupt_asset(self):
        origin = self.root / "origin"
        stage = self.root / "stage"
        origin.mkdir()
        stage.mkdir()
        name = "CodeCallNavigator.zip"
        original = b"release artifact"
        checksum = hashlib.sha256(original).hexdigest()

        with self.assertRaises(OSError):
            install_suite.download_verified_asset(origin.as_uri(), stage, name, checksum)
        self.assertFalse((stage / name).exists())

        source = origin / name
        source.write_bytes(b"corrupt")
        with self.assertRaisesRegex(RuntimeError, "Release checksum mismatch"):
            install_suite.download_verified_asset(origin.as_uri(), stage, name, checksum)

        source.write_bytes(original)
        install_suite.download_verified_asset(origin.as_uri(), stage, name, checksum)
        self.assertEqual((stage / name).read_bytes(), original)

    @unittest.skipUnless(sys.platform == "darwin", "Release archives use macOS ditto")
    def test_codex_archive_launcher_keeps_executable_mode_and_binds_spaced_paths(self):
        archives = self.root / "archives"
        package_agent_integrations.build(ROOT, ["codex"], archives)
        host = install_suite.HOSTS["codex"]
        archive = archives / f"{host.package}.zip"
        stage = self.root / "stage"
        stage.mkdir()
        extracted = install_suite.unpack(archive, stage, host.package)

        mcp = self.root / "MCP with spaces"
        mcp.write_text('#!/bin/sh\nprintf "%s\\n" "$@"\n')
        mcp.chmod(0o755)
        cli = self.root / "engine with spaces"
        runtime = install_suite.RuntimePaths(cli, mcp)
        install_suite.prepare_catalog(host, extracted, 7, runtime)
        server = json.loads((extracted / host.mcp_config).read_text())["mcpServers"]["codecallnavigator"]
        launcher = extracted / server["command"]
        output = subprocess.check_output([launcher, *server["args"]], text=True)
        self.assertEqual(output.splitlines(), ["--engine", str(cli)])

    def test_foreign_catalog_is_preserved(self):
        source = self.root / "source"
        destination = self.root / "existing"
        source.mkdir()
        destination.mkdir()
        existing = destination / "settings.json"
        existing.write_text("existing files")

        with self.assertRaisesRegex(RuntimeError, "unrelated marketplace"):
            install_suite.publish_catalog(source, destination)

        self.assertEqual(existing.read_text(), "existing files")
        self.assertEqual(list(destination.iterdir()), [existing])

    def test_catalog_interrupt_during_replacement_finishes_publication(self):
        source = self.root / "source"
        destination = self.root / "catalog"
        source.mkdir()
        destination.mkdir()
        for catalog in (source, destination):
            (catalog / install_suite.CATALOG_MARKER).write_text(install_suite.SUITE + "\n")
        (source / "version").write_text("new")
        (destination / "version").write_text("old")
        replace = os.replace

        def interrupt_after_displacement(old, new):
            replace(old, new)
            if old == destination:
                signal.raise_signal(signal.SIGINT)

        with patch.object(os, "replace", side_effect=interrupt_after_displacement):
            with self.assertRaisesRegex(KeyboardInterrupt, "SIGINT"):
                install_suite.publish_catalog(source, destination)

        self.assertEqual((destination / "version").read_text(), "new")
        self.assertEqual(set(self.root.iterdir()), {source, destination})
