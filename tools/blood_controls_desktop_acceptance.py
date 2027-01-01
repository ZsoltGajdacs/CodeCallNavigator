"""Exercise AppKit appearance and AX on the already built controls probe."""
import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

from verification.desktop_session import DEFERRED_DESKTOP_EXITS, DesktopStatus, desktop_status

ROOT = Path(__file__).resolve().parents[1]
CACHE = ROOT / 'target/verification/blood-controls'
PROBE = CACHE / 'ui-controls'
STAMP = CACHE / 'fingerprint'
ASSETS = ROOT / 'vendor/rune/crates/rune/assets'
JOURNEYS = ('project', 'lookup', 'entries')
FIXTURES = ('desktop_native_entries.blood', 'desktop_native_project.blood')
NATIVE_SOURCES = FIXTURES + tuple(f'ui_native_{name}.blood' for name in JOURNEYS)


def fingerprint(binary):
    digest = hashlib.sha256(binary.read_bytes())
    for directory in ('blood', 'blood/core', 'blood/desktop', 'blood/ui', 'tools/verification'):
        for path in sorted((ROOT / directory).iterdir()):
            if path.is_file() and (directory != 'tools/verification' or path.name in NATIVE_SOURCES +
                                   ('ui_controls.blood', 'ui_shell_probe.blood', 'ui_access.m', 'blood_build.py')):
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


def check_header_scales():
    # The attached display supplies one backing scale. Verify the same
    # production header at both scales independently of the Rust application.
    with tempfile.TemporaryDirectory(dir=CACHE) as temp:
        for width, height in ((1050, 680), (1420, 900)):
            for scale in (1, 2):
                for theme in ('light', 'dark'):
                    image = Path(temp) / f'{theme}-{width}-{scale}.png'
                    print(f'Blood header: {width}x{height} {scale}x {theme}', flush=True)
                    subprocess.run([PROBE, image, str(scale), theme, ASSETS, str(width), str(height)],
                                   check=True, timeout=45, stdout=subprocess.DEVNULL)
                    with image.open('rb') as stream:
                        header = stream.read(24)
                    if (header[:8] != b'\x89PNG\r\n\x1a\n'
                            or int.from_bytes(header[16:20], 'big') != width * scale
                            or int.from_bytes(header[20:24], 'big') != height * scale):
                        raise ValueError(f'Unexpected header capture dimensions for {image.name}')


if __name__ == '__main__':
    if not PROBE.exists() or not STAMP.exists() or STAMP.read_text() != fingerprint(PROBE):
        raise SystemExit('Missing or outdated Blood controls probe. Rebuild with the original final selector.')
    check_header_scales()
    failures = []
    for mode in ('access', 'shell', *JOURNEYS):
        status = desktop_status()
        if status != DesktopStatus.READY:
            if failures:
                raise SystemExit(', '.join(failures))
            print(DEFERRED_DESKTOP_EXITS[status])
            raise SystemExit(status)
        with tempfile.TemporaryDirectory(dir=CACHE) as temp:
            folder = Path(temp) / '例'
            folder.mkdir()
            env = dict(os.environ, CCN_PICKER_FIXTURE=str(folder.resolve()))
            print(f'Blood desktop: {mode}', flush=True)
            try:
                result = subprocess.run([PROBE, mode, ASSETS],
                                        timeout=90 if mode == 'shell' else 45, env=env)
            except subprocess.TimeoutExpired:
                failures.append(f'{mode} timed out')
            else:
                if result.returncode:
                    failures.append(f'{mode} exited {result.returncode}')
    if failures:
        raise SystemExit(', '.join(failures))
