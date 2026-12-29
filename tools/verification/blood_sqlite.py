"""Build the Blood SQLite adapter from Rust's pinned amalgamation."""

import hashlib
import io
import os
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile


_CRATE = "libsqlite3-sys-0.39.1"
_SHA256 = "14a5f01b87b92705d07b433c06f96cbc764637d81a0bffb5734ce17cf0f9a2b3"


def _amalgamation(directory: Path) -> None:
    cache = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo")) / "registry" / "cache"
    package = next(iter(sorted(cache.glob(f"*/{_CRATE}.crate"))), None)
    if package is None:
        raise FileNotFoundError(f"{_CRATE}.crate missing from {cache}, run cargo fetch --locked")
    data = package.read_bytes()
    if hashlib.sha256(data).hexdigest() != _SHA256:
        raise ValueError(f"{package} does not match the pinned Cargo.lock checksum")
    with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz") as archive:
        for name in ("sqlite3.c", "sqlite3.h"):
            with archive.extractfile(f"{_CRATE}/sqlite3/{name}") as source:
                (directory / name).write_bytes(source.read())


def stage_sqlite(package: Path, *, optimize=True) -> None:
    """Compile the pinned SQLite core and adapter in the isolated build copy."""
    adapter = Path(__file__).resolve().parents[2] / "blood/native/database.c"
    native = package.resolve() / "native"
    native.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=native) as work:
        directory = Path(work)
        _amalgamation(directory)
        # Match libsqlite3-sys's bundled features. Only the immutable reader
        # enables filename URI interpretation. Never load external extensions.
        features = (
            "CORE", "DEFAULT_FOREIGN_KEYS=1", "ENABLE_API_ARMOR", "ENABLE_COLUMN_METADATA",
            "ENABLE_DBSTAT_VTAB", "ENABLE_FTS3", "ENABLE_FTS3_PARENTHESIS", "ENABLE_FTS5",
            "ENABLE_JSON1", "ENABLE_RTREE", "ENABLE_STAT4", "SOUNDEX", "THREADSAFE=1",
            "OMIT_LOAD_EXTENSION",
        )
        env = os.environ.copy()
        if sys.platform == "darwin":
            env["MACOSX_DEPLOYMENT_TARGET"] = "15.0"
        subprocess.run(
            ["cc", "-O2" if optimize else "-O0", "-fPIC", "-fvisibility=hidden", "-I.", "-DHAVE_USLEEP=1",
             "-DHAVE_ISNAN", "-D_POSIX_THREAD_SAFE_FUNCTIONS",
             *(f"-DSQLITE_{name}" for name in features), "-c", "sqlite3.c", adapter],
            cwd=directory, env=env, check=True,
        )
        library = directory / "libccn_sqlite.a"
        subprocess.run(["ar", "rcs", library, directory / "sqlite3.o", directory / "database.o"], check=True)
        library.replace(native / library.name)
