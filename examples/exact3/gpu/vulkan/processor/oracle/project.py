"""Build exactly the manifest and the shared K modules without a Rust checkout."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess

def stage(directory):
    directory.mkdir(exist_ok=True, parents=True)
    sources = Path("join.txt").read_text().splitlines()
    assert set(sources) == {p.name for p in Path.cwd().glob("*.lsrk")}
    body = "\n".join(Path(name).read_text() for name in sources)
    for name in re.findall(r'^from "(.*?.lsrk)" import', body, re.M):
        shutil.copyfile(Path("../shared") / name, directory / name)
    unit = directory / "observations.lsrk"
    unit.write_text(body)
    return unit

def main():
    assert "RUST_TREE" not in os.environ
    folder = Path(os.environ["S"]) / "standalone"
    if folder.exists():
        shutil.rmtree(folder)
    unit = stage(folder)
    laser = os.environ["LASER"]
    version = subprocess.check_output([laser, "--version"], text=True)
    compiler = re.search(r"git=([a-f0-9]+)", version)[1]
    assert compiler == os.environ["K_PIN"]
    data = dict(compiler=compiler, sources={p.name:hashlib.sha256(p.read_bytes()).hexdigest()
                                          for p in sorted(folder.glob("*.lsrk"))})
    for target, flags in [("native64", ["--static-lib", "libprocessor.a"]),
                          ("wasm32", ["-o", "processor.wasm"])]:
        args = ["build", unit.name, "--release", "--lean", "--target="+target, *flags]
        out = subprocess.check_output([laser, *args], cwd=folder, text=True)
        print(out.splitlines()[0], flush=True)
        approved, total = map(int, re.search(r"LEAN (\d+)/(\d+)", out).groups())
        artifact = folder / flags[-1]
        assert artifact.stat().st_size > 0
        data[target] = dict(command=["$LASER", *args], approved=approved, total=total,
                            residual=total-approved)
    (folder/"evidence.json").write_text(json.dumps(data, indent=2)+"\n")

if __name__ == "__main__":
    main()
