"""Run kmutate over the sources in the already recorded three-arm suites.

Run after check.sh with TMPDIR set to the same scratch directory. A
per-file temporary root keeps generated sources out of git. An owner-only
file instead uses its generated Session and the native recording harness.
"""
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

root = Path(__file__).resolve().parents[1]
targets = {
    "core/work": "tables_replay",
    "core/pages": "partcases",
    "core/parts": "partcases",
    "core/retire": "release_cases",
    "core/grapheme": "replay",
    "core/linebreak": "lines",
    "core/windows": "windows",
    "core/scan": "scan_edges",
    "core/owner": ("parts", "TePartsOwner", "oracle/owner.rs"),
    "core/scan_owner": ("scan", "TeScanOwner", "oracle/scan.rs"),
    "flow/whitespace": "flow_tests",
    "flow/items": "flow_tests",
    "flow/publish": "publish_tests",
    "flow/views": "view_tests",
    "core/inline": "inline_cases",
    "core/edges": "edge_cases",
    "flow/index": "index_cases",
    "flow/store": "store_cases",
    "flow/item_owner": ("store", "TeItemsOwner", "flow/oracle/store.rs"),
    "flow/paragraph": "paragraph_tests",
    "flow/owner": ("paragraph", "TeFlowOwner", "flow/oracle/owner.rs"),
}


for manifest in root.glob("*/join.txt"):
    if manifest.parent.name=="flow":
        continue
    for name in manifest.read_text().splitlines():
        if name.endswith(".lsrk"):
            targets[manifest.parent.name+"/"+name[:-5]]="cases"


def prepared(key):
    suite = targets[key]
    base = Path(os.environ["TMPDIR"])
    group = key.split("/")[0]
    if group!="core":
        base = base / group
    path = root / (key+".lsrk")
    source = path.read_text()
    if type(suite) is tuple:
        return base, path, (base / (suite[0]+".lsrk")).read_text(), source
    unit = (base / (suite+".lsrk")).read_text()
    source = re.sub('^from .*$', '', source, flags=re.M).strip()
    # The portable harness exports additional typed helpers for its Rust binding.
    return base, path, unit, source


def probe():
    key = os.environ["TE_KEY"]
    suite = targets[key]
    current = Path.cwd()
    laser = os.environ["LASER"]
    baseline = Path(os.environ["TE_BASE"])
    prefix = (baseline / "before").read_text()
    suffix = (baseline / "after").read_text()
    source = Path(Path(key).name+".lsrk").read_text()
    unit = prefix + re.sub('^from .*$', '', source, flags=re.M).strip() + suffix
    # Only original production lines are varied. Keep ABI export markers
    # from the recorded replay, including those added by the harness.
    for name in (baseline / "exports").read_text().splitlines():
        unit = re.sub("^fn "+name+r"\(", "@export_abi\npub fn "+name+"(", unit, flags=re.M)
    if type(suite) is str:
        Path("mutant_test.lsrk").write_text(unit)
        return subprocess.call([laser, "test", "mutant_test.lsrk", "--target=native64", "--json"])
    module, owner, harness = suite
    Path(module+".lsrk").write_text(unit)
    for f in (baseline / "records").glob("*.bin"):
        Path(f.name).symlink_to(f)
    env = dict(os.environ, TMPDIR=str(current))
    paged = ["--paged"] if module=="parts" else []
    subprocess.run([laser,"build",module+".lsrk","--owner",owner,*paged,"--lean","--release",
                    "--emit-abi",module,"--static-lib","lib"+module+".a"],env=env,check=True)
    subprocess.run(["rustc","--edition=2021","-O","-L","native=.","-l","static="+module,
                    root/harness,"-o","compare"],env=env,check=True)
    return subprocess.call(["./compare"],env=env)


def launch(key, baseline, folder, limit, command):
    if not 1 <= int(limit) <= 40:
        raise ValueError("a sweep must select 1 to 40 faults")
    import json
    from sample_check import commands, current, environment, inputs, result, scratch
    from run import compiler_pin, rust_pin
    identity = environment(compiler_pin(), rust_pin, root)
    if current(key, scratch, identity):
        print("Unchanged sample", key, flush=True)
        return
    if key in targets and isinstance(targets[key], tuple):
        from fast_replay import compile_observer
        src = scratch if key.startswith("core/") else scratch/key.split("/")[0]
        compile_observer(baseline, src, root/targets[key][2])
    receipt = dict(inputs=identity, files=inputs(key, scratch), scripts=commands(key))
    for name in ("results.tsv", "checked.json"):
        (baseline/name).unlink(missing_ok=True)
    prefix = 'source "$LANE_ROOT/lane-env.sh" && ' if os.environ.get("LANE_ROOT") else ""
    env = dict(os.environ, TE_KEY=key, TE_DRIVER=str(Path(__file__).resolve()),
               TE_FAST=str(root/"oracle/fast_replay.py"), TE_BASE=str(baseline),
               PYTHONDONTWRITEBYTECODE="1")
    args = ["kmutate", folder / (Path(key).name+".lsrk"), "--root", folder, "--jobs", "1",
            "--seed", "1", "--timeout", "420", "--max", str(limit), "--out", baseline / "results.tsv",
            "--fast", prefix+'python3 "$TE_FAST"', "--run", prefix+command]
    print(key, flush=True)
    proc = subprocess.run(args, env=env)
    if proc.returncode not in (0,1):
        proc.check_returncode()
    group = key.split("/")[0]
    raw = (baseline/"results.tsv").read_text().splitlines()[1:]
    rows = [(group+"/"+"\t".join(line.split("\t")[:7])+"\n").encode() for line in raw]
    assert all(line.startswith((key+".lsrk\t").encode()) for line in rows)
    receipt.update(result(rows))
    (baseline/"checked.json").write_text(json.dumps(receipt, indent=2)+"\n")
    proc.check_returncode()


def campaign(key, limit):
    src, path, unit, original = prepared(key)
    baseline = Path(os.environ["TMPDIR"]) / "fault_checks" / key
    folder = baseline / "root"
    folder.mkdir(parents=True, exist_ok=True)
    (baseline / "records").mkdir(exist_ok=True)
    if isinstance(targets[key], tuple):
        for f in src.glob("*.bin"):
            shutil.copyfile(f, baseline / "records" / f.name)
    shutil.copyfile(path, folder / path.name)
    exports = []
    if original not in unit:
        for fn in re.findall(r"^fn (\w+)\(", original, re.M):
            if "\n@export_abi\npub fn "+fn+"(" in unit:
                exports.append(fn)
                original = re.sub("^fn "+fn+r"\(", "@export_abi\npub fn "+fn+"(", original, flags=re.M)
    assert unit.count(original)==1, path
    before, after = unit.split(original)
    (baseline / "before").write_text(before)
    (baseline / "after").write_text(after)
    (baseline / "exports").write_text("\n".join(exports))
    launch(key, baseline, folder, limit, 'python3 "$TE_DRIVER" --probe')


if __name__ == "__main__":
    if sys.argv[1:] == ["--probe"]:
        sys.exit(probe())
    if len(sys.argv) < 3:
        sys.exit("usage: mutate.py LIMIT CHANGED_FILE [CHANGED_FILE ...]")
    for key in dict.fromkeys(sys.argv[2:]):
        campaign(key, sys.argv[1])
