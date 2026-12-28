"""Stage the Blood engine's encoder from the same pinned source as Rust."""

import hashlib
import io
import os
from pathlib import Path, PurePosixPath
import subprocess
import tarfile
import tempfile


_CRATE = "zstd-sys-2.1.3+zstd.1.5.7"
_SHA256 = "f729a06d0257428fd9d997ac8db7e1407bd0262ab016b085b36bc52957c0052d"


def _pinned_source() -> bytes:
    home = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
    cache = home / "registry" / "cache"
    for path in sorted(cache.glob(f"*/{_CRATE}.crate")):
        data = path.read_bytes()
        if hashlib.sha256(data).hexdigest() == _SHA256:
            return data
        raise ValueError(f"{path} does not match the pinned Cargo.lock checksum")
    raise FileNotFoundError(f"{_CRATE}.crate missing from {cache}, run cargo fetch --locked")


def _extract_encoder(directory: Path) -> None:
    prefix = PurePosixPath(_CRATE, "zstd", "lib")
    with tarfile.open(fileobj=io.BytesIO(_pinned_source()), mode="r:gz") as archive:
        for member in archive:
            path = PurePosixPath(member.name)
            if not member.isfile() or not path.is_relative_to(prefix):
                continue
            relative = path.relative_to(prefix)
            if relative.parent == PurePosixPath("."):
                if relative.name not in {"zstd.h", "zstd_errors.h"}:
                    continue
            elif relative.parent.as_posix() not in {"common", "compress"}:
                continue
            if relative.suffix not in {".c", ".h"} or relative.name == "xxhash.c":
                continue
            target = directory / relative
            target.parent.mkdir(exist_ok=True)
            with archive.extractfile(member) as source:
                target.write_bytes(source.read())


def stage_native(engine: Path) -> None:
    """Compile only in the isolated engine copy, leaving Cargo's cache untouched."""
    engine = engine.resolve()
    native = engine / "native"
    native.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=native) as work:
        directory = Path(work)
        _extract_encoder(directory)
        sources = [engine / "codec.c", *sorted(directory.glob("*/*.c"))]
        # Match zstd-sys's private xxhash build and avoid optional assembly.
        subprocess.run(
            [
                "cc", "-O2", "-fPIC", "-fvisibility=hidden", "-I.", "-Icommon",
                "-DXXH_PRIVATE_API", "-DZSTD_DISABLE_ASM", "-DZSTD_LEGACY_SUPPORT=0",
                "-DZSTD_LIB_DEPRECATED=0", "-c", *sources,
            ],
            cwd=directory,
            check=True,
        )
        library = directory / "libccn_zstd.a"
        subprocess.run(["ar", "rcs", library, *sorted(directory.glob("*.o"))], check=True)
        library.replace(native / library.name)
