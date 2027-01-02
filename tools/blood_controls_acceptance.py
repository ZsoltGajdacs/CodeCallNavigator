"""Run Blood rendering and host input journeys on offscreen surfaces."""
import subprocess
import tempfile
from pathlib import Path

from blood_controls_desktop_acceptance import ASSETS, BOUNDARY_CHECKS, CACHE, JOURNEYS, PROBE, require_probe


def check_captures():
    # An empty size argument renders the isolated control sheet. Explicit
    # shell dimensions also exercise popup and freshness workflow frames.
    with tempfile.TemporaryDirectory(dir=CACHE) as temp:
        for dimensions in ((), (1050, 680), (1420, 900)):
            width, height = dimensions or (640, 360)
            for scale in (1, 2):
                for theme in ('light', 'dark'):
                    image = Path(temp) / f'{theme}-{width}-{scale}.png'
                    print(f'Blood offscreen: {width}x{height} {scale}x {theme}', flush=True)
                    subprocess.run([PROBE, image, str(scale), theme, ASSETS, *map(str, dimensions)],
                                   check=True, timeout=45, stdout=subprocess.DEVNULL)
                    check_image(image, width * scale, height * scale)


def check_image(image, width, height):
    with image.open('rb') as stream:
        header = stream.read(24)
    if (header[:8] != b'\x89PNG\r\n\x1a\n'
            or int.from_bytes(header[16:20], 'big') != width
            or int.from_bytes(header[20:24], 'big') != height):
        raise ValueError(f'Unexpected capture dimensions for {image.name}')


if __name__ == '__main__':
    require_probe()
    check_captures()
    failures = []
    for mode in ('keys', *JOURNEYS, *BOUNDARY_CHECKS):
        print(f'Blood headless: {mode}', flush=True)
        result = subprocess.run([PROBE, mode, ASSETS, CACHE], timeout=45)
        if result.returncode:
            failures.append(f'{mode} exited with {result.returncode}')
            continue
        if mode == 'boundaries':
            frames = set()
            names = [f'{variant}-{zoom}' for variant in ('expanded', 'compact', 'legacy', 'standalone')
                     for zoom in ('fit', 'detail')]
            names.extend(('drag', 'trace'))
            for name in names:
                capture = CACHE / f'boundary-{name}.png'
                check_image(capture, 2840, 1800)
                frames.add(capture.read_bytes())
            if len(frames) != len(names):
                raise ValueError('Boundary template or zoom reused an earlier frame')
    if failures:
        raise SystemExit('\n'.join(failures))
