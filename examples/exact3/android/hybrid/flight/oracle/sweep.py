"""Run the fast Wasm replay against small edits in a private group copy."""
from pathlib import Path
import hashlib
import json
import os
import shutil
import subprocess
import sys
import tempfile

root = Path(__file__).resolve().parents[2]
group = root / "flight"
oracle = group / "oracle"
work = Path(os.environ["TMPDIR"])


def inputs():
    files = [group / s.strip() for s in (group / "join.txt").read_text().splitlines()]
    files.extend(root / "shared" / (name+".lsrk") for name in
                 ("error", "frame_store", "invokers", "rows_store", "visits",
                  "accent", "nodes", "faces"))
    files.extend(root / "oracle" / (name+".py") for name in
                 ("group", "combined", "check", "review", "bridge", "integration"))
    files.extend(root / item for item in (
        "shared/oracle/labels.py", "vendor/base/order.lsrk", "types.lsrk", "GROUPS.tsv", "oracle/group.lsrk", "oracle/group.js",
        "vendor/scene/bytes.lsrk", "vendor/model/tags.lsrk",
        "vendor/location/store.lsrk", "vendor/location/study.lsrk",
        "flight/oracle/vectors.txt", "flight/oracle/replay.lsrk",
        "flight/check.sh", "flight/join.txt", "flight/oracle/sweep.py"))
    files.extend(oracle / (file.stem + ".tsv") for file in group.glob("*.lsrk"))
    return {str(p.resolve().relative_to(root)): hashlib.sha256(p.read_bytes()).hexdigest()
            for p in files}


def sweep(names):
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        for dep in ("vendor", "oracle", "shared", "flight"):
            shutil.copytree(root / dep, Path(tmp) / dep)
        for item in ("types.lsrk", "GROUPS.tsv"):
            shutil.copyfile(root / item, Path(tmp) / item)
        for file in sorted(group.glob("*.lsrk")):
            if names and file.stem not in names:
                continue
            output = work / (file.stem + ".tsv")
            output.unlink(missing_ok=True)
            cmd = ["kmutate", "flight/" + file.name, "--root", ".", "--run",
                   'CARGO_TARGET_DIR="$KMUTATE_ROOT/target" ./flight/check.sh mutant',
                   "--jobs", "2", "--max", "40", "--out", str(output)]
            rc = subprocess.run(cmd, cwd=tmp).returncode
            if rc not in (0, 1) or not output.is_file():
                raise SystemExit(rc or 1)
            shutil.copyfile(output, oracle / output.name)


if __name__ == "__main__":
    receipt = oracle / "sweep.json"
    if sys.argv[1] == "audit":
        sweep(sys.argv[2:])
        receipt.write_text(json.dumps(dict(compiler=os.environ["K_PIN"], inputs=inputs()),
                                      sort_keys=True, indent=2) + "\n")
    else:
        if json.loads(receipt.read_text()) != dict(compiler=os.environ["K_PIN"], inputs=inputs()):
            raise SystemExit("Mutation inputs changed. Run ./check.sh audit")
