import json
import os
from pathlib import Path


def measure(run, dest):
    lib = (Path(os.environ["RUST_TREE"]) / "session/src/lib.rs").read_text()
    start = lib.index("pub(crate) fn digest(")
    rust = lib[start:lib.index("\n}", start)+2]
    (dest/"bench.rs").write_text(rust+"\n"+Path("oracle/bench.rs").read_text())
    run("rustc", "--edition=2021", "-Copt-level=3", "bench.rs", "-Lnative=.", "-lstatic=resident")
    p = run("./bench")
    print(p.stdout)
    return dict(name="continued FNV-1a over 4096 journal bytes", input_bytes=4096,
                iterations=10000, heap_bytes_per_digest=0,
                samples_ns=[json.loads(line) for line in p.stdout.splitlines()])
