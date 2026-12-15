"""Additional native ABI check for the owning rows from tests/data.rs."""
import json
import os
from pathlib import Path
import subprocess


def check_camp():
    root = Path(os.environ["SCHEMA_DIR"])
    work = Path.cwd()
    game = Path(os.environ["RUST_TREE"])/"game"
    artifacts = [json.loads(line) for line in Path("cargo.log").read_text().splitlines()
                 if line.startswith("{")]
    libs = [Path(f) for a in artifacts for f in a.get("filenames", [])]
    core = next(p for p in libs if p.name == "libexact_game_core.rlib")
    source = (game/"core/tests/data.rs").read_text()+"\n"+(root/"oracle/camp.rs").read_text()
    Path("camp.rs").write_text(source)
    args = ["rustc", "--edition=2021", "-Aunused", "--extern", f"exact_game_core={core}"]
    args.extend("-Ldependency="+str(p) for p in {p.parent for p in libs})
    args.extend(["-Lnative="+str(work), "-lstatic=schema", work/"camp.rs", "-o", work/"camp"])
    subprocess.run(args, cwd=game, check=True, env=dict(os.environ, SCHEMA_ABI=str(work/"abi/schema.rs"),
                                                        CARGO_PKG_NAME="schema-oracle"))
    result = subprocess.check_output(["./camp"], text=True)
    Path("camp.log").write_text(result)
    runs = [line.split() for line in result.splitlines()]
    assert len(runs) == 7 * (11+6)
    return dict(snapshots=len(runs)//(11+6), runs=len(runs), rows=sum(int(v[1]) for v in runs),
                bytes=sum(int(v[2]) for v in runs))


if __name__ == "__main__":
    print(check_camp())
