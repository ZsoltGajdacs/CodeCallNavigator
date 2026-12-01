"""Locked Cargo build for the standalone Rust semantic analysis worker."""
from pathlib import Path


NAME = "codecallnavigator-rust-analyzer"
MANIFEST = Path("tools/rust-analyzer/Cargo.toml")


def build_command(*, release, target_dir=None):
    command = ["cargo", "build", "--locked", "--manifest-path", str(MANIFEST)]
    if release:
        command.append("--release")
    if target_dir is not None:
        command.extend(["--target-dir", str(target_dir)])
    return command
