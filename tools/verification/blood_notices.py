"""Collect notices from the same offline inputs as the standalone Blood engine."""
import hashlib
import io
import os
from pathlib import Path
import shutil
import subprocess
import tarfile
import tomllib

from package import ROOT, adapter_notices, rust_notices
from rust_worker import MANIFEST as WORKER_MANIFEST
from verification import blood_native, blood_sqlite
from verification.blood_boundaries import BLOOD_VERSION


def sdk_notices(destination: Path):
    executable = shutil.which("blood")
    if executable is None:
        raise FileNotFoundError("Cannot locate the Blood SDK used for packaging")
    # A launcher can dispatch to a different toolchain than its adjacent notices.
    version = subprocess.check_output([executable, '--version'], text=True,
                                      env=dict(os.environ, BLOOD_TOOLCHAIN='local'))
    if not version.startswith(f'blood {BLOOD_VERSION} '):
        raise ValueError(f'Put the Blood {BLOOD_VERSION} SDK on PATH before packaging notices')
    sdk = Path(executable).resolve().parent
    destination.mkdir()
    for name in ("LICENSE", "THIRD-PARTY-NOTICES.md", "UNICODE-LICENSE.txt"):
        source = sdk / name
        if not source.is_file() or source.stat().st_size == 0:
            raise FileNotFoundError(f"Missing Blood SDK notice: {source}")
        shutil.copy2(source, destination / name)
    shutil.copy2(ROOT / "blood/package.lock", destination)


def crate_member(crate: str, checksum: str, member: str) -> bytes:
    home = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
    cache = home / "registry/cache"
    for path in sorted(cache.glob(f"*/{crate}.crate")):
        data = path.read_bytes()
        if hashlib.sha256(data).hexdigest() != checksum:
            raise ValueError(f"{path} does not match the pinned native source")
        with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz") as archive:
            with archive.extractfile(f"{crate}/{member}") as source:
                return source.read()
    raise FileNotFoundError(f"Missing pinned {crate}.crate in {cache}")


def native_notices(notices: Path, lock: Path):
    # The crate wrapper licenses alone do not describe the embedded C sources.
    # Require the worker inventory to cover the exact two native inputs as well.
    crates = {f"{p['name']}-{p['version']}": p.get("checksum")
              for p in tomllib.loads(lock.read_text())["package"]}
    for native in (blood_native, blood_sqlite):
        if crates.get(native._CRATE) != native._SHA256:
            raise ValueError(f"Worker lock differs from the native pin for {native._CRATE}")
    zstd = notices / "zstd"
    zstd.mkdir()
    license_text = crate_member(blood_native._CRATE, blood_native._SHA256, "zstd/LICENSE")
    (zstd / "LICENSE").write_bytes(license_text)
    sqlite = notices / "SQLite"
    sqlite.mkdir()
    header = crate_member(blood_sqlite._CRATE, blood_sqlite._SHA256, "sqlite3/sqlite3.h")
    attribution, separator, _ = header.partition(b"\n********")
    if not separator or b"disclaims copyright" not in attribution:
        raise ValueError("Review the SQLite amalgamation's changed public domain notice")
    (sqlite / "LICENSE").write_bytes(attribution + b"\n*/\n")


def blood_notices(resources: Path):
    notices = adapter_notices(resources)
    sdk_notices(notices / "Blood")
    # The worker is an independent locked Cargo workspace. Resolving the
    # desktop workspace here would require Rune even on a CLI-only host.
    rust = notices / "rust"
    rust_notices(rust, (WORKER_MANIFEST,))
    lock = ROOT / WORKER_MANIFEST.with_name("Cargo.lock")
    shutil.copy2(lock, rust)
    native_notices(notices, lock)
