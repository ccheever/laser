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
                  "accent", "nodes", "faces", "modal"))
    files.extend(root / "oracle" / (name+".py") for name in
                 ("group", "combined", "check", "review", "bridge", "integration", "navigation"))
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
            cmd = ["kmutate", "flight/" + file.name, "--root", ".", "--fast",
                   'CARGO_TARGET_DIR="$KMUTATE_ROOT/target" ./flight/check.sh mutant',
                   "--run", 'CARGO_TARGET_DIR="$KMUTATE_ROOT/target" ./flight/check.sh replay',
                   "--jobs", "2", "--max", "40", "--out", str(output)]
            rc = subprocess.run(cmd, cwd=tmp).returncode
            if rc not in (0, 1) or not output.is_file():
                raise SystemExit(rc or 1)
            shutil.copyfile(output, oracle / output.name)


def verify(receipt):
    prior = json.loads(receipt.read_text())
    current = inputs()
    if prior["compiler"] != os.environ["K_PIN"]:
        raise SystemExit("Compiler changed. Refresh the mutation sample.")
    if prior["inputs"] == current:
        return
    # Keep the pre-handoff sample intact. None of the five K sources
    # or the Wasm replay calls the additional provider exports. The
    # manifest and package driver changed outside the mutant path.
    context = json.loads((oracle/"seam-inputs.json").read_text())
    assert context["sample"] == hashlib.sha256(receipt.read_bytes()).hexdigest()
    additions = {"shared/retained_api.lsrk","shared/modal_api.lsrk","shared/modal.lsrk",
                 "oracle/navigation.py"}
    changes = {"flight/join.txt","GROUPS.tsv","oracle/integration.py","flight/oracle/sweep.py"}
    assert set(context["inputs"]) == additions | changes
    original = (group/"join.txt").read_bytes()
    for api in (b"modal", b"retained"):
        original = original.replace(b"../shared/"+api+b"_api.lsrk\n", b"")
    assert hashlib.sha256(original).hexdigest() == prior["inputs"]["flight/join.txt"]
    if current != {**prior["inputs"], **context["inputs"]}:
        raise SystemExit("Mutation inputs changed. Inspect the affected files before refreshing.")


if __name__ == "__main__":
    receipt = oracle / "sweep.json"
    if sys.argv[1] == "audit":
        sweep(sys.argv[2:])
        receipt.write_text(json.dumps(dict(compiler=os.environ["K_PIN"], inputs=inputs()),
                                      sort_keys=True, indent=2) + "\n")
    else:
        verify(receipt)
