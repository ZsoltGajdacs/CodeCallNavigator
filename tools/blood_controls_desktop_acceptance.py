"""Exercise AppKit appearance and AX on the already built controls probe."""
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
CACHE = ROOT / 'target/verification/blood-controls'
PROBE = CACHE / 'ui-controls'
STAMP = CACHE / 'fingerprint'


def fingerprint(binary):
    digest = hashlib.sha256(binary.read_bytes())
    for directory in ('blood', 'blood/ui', 'tools/verification'):
        for path in sorted((ROOT / directory).iterdir()):
            if path.is_file() and (directory != 'tools/verification' or path.name in
                                   ('ui_controls.blood', 'ui_access.m', 'blood_build.py')):
                digest.update(str(path.relative_to(ROOT)).encode() + b'\0')
                digest.update(hashlib.sha256(path.read_bytes()).digest())
    return digest.hexdigest()


def retain(binary):
    CACHE.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=CACHE) as temp:
        probe = Path(temp) / PROBE.name
        stamp = Path(temp) / STAMP.name
        shutil.copy2(binary, probe)
        stamp.write_text(fingerprint(probe))
        os.replace(probe, PROBE)
        os.replace(stamp, STAMP)


if __name__ == '__main__':
    if not PROBE.exists() or not STAMP.exists() or STAMP.read_text() != fingerprint(PROBE):
        raise SystemExit('Missing or outdated Blood controls probe. Rebuild with the original final selector.')
    subprocess.run([PROBE, 'access', ROOT / 'vendor/rune/crates/rune/assets'], timeout=45, check=True)
