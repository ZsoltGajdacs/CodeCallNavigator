"""Embed the published schema companions in the isolated filesystem adapter."""

from pathlib import Path
import subprocess
import tempfile


def stage_storage(engine: Path) -> None:
    docs = Path(__file__).resolve().parents[2] / "docs"
    sources = ("graph.manifest.schema.json", "graph.schema.json", "graph-bundle.md")
    native = engine.resolve() / "native"
    native.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(dir=native) as work:
        directory = Path(work)
        with (directory / "companions.h").open("w") as header:
            for index, name in enumerate(sources):
                data = (docs / name).read_bytes()
                print(f"static const unsigned char part{index}[] = {{", file=header)
                for start in range(0, len(data), 32):
                    print(",".join(map(str, data[start:start + 32])) + ",", file=header)
                print("};", file=header)
            print("static const unsigned char *ccn_companions[]={part0,part1,part2};", file=header)
            print("static const size_t ccn_sizes[]={sizeof part0,sizeof part1,sizeof part2};", file=header)
        obj = directory / "storage.o"
        subprocess.run(["cc", "-O2", "-fPIC", "-I", directory, "-c", engine / "storage.c", "-o", obj],
                       check=True)
        subprocess.run(["ar", "rcs", native / "libccn_storage.a", obj], check=True)
