"""File-local replay for seeded faults, using only precomputed test inputs."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess

ROOT = Path(__file__).resolve().parents[1]
TARGET = Path(os.environ["CARGO_TARGET_DIR"]).resolve()
# kmutate evaluates both commands in a new copy, with its own working directory.
ENV = 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh" || exit 1; fi; '


def digest(value):
    return hashlib.sha256(value).hexdigest()


def fingerprint(value):
    return digest(json.dumps(value, sort_keys=True, separators=(",", ":")).encode())


def test_exports(body):
    # The original group tests use native-only declarations. The newer
    # fixtures already have ABI exports. Never add a second attribute.
    return re.sub(rb'(?m)(?<!@export_abi\n)^pub fn test_', b'@export_abi\npub fn test_', body)


def inputs(files):
    return {name: digest(body) for name, body in sorted(files.items())}


def record(compiler, files, commands):
    return fingerprint(dict(compiler=compiler, files=inputs(files), commands=commands))


def commands(assemble, module="mutated", render=False):
    # The first stage has no Cargo build, Rust oracle or unrelated vectors.
    flags = f'"$LASER" build {module}.lsrk --target=wasm32 --dev --lean'
    run = "node render.cjs render.wasm native-vectors" if render else f"node wasm.cjs {module}.wasm"
    fast = ENV + assemble + flags + " && " + run
    # Check the surviving programs on all native arms. The renderer has
    # a host-facing ABI only, so compare its release Wasm bytes instead.
    full = fast.replace("--dev", "--release") if render else (
        ENV + assemble + f'"$LASER" test {module}.lsrk --json')
    return fast, full


def stage(key, files):
    folder = TARGET / "vulkan_faults" / key
    work = folder / "unit"
    if work.exists():
        shutil.rmtree(work)
    work.mkdir(parents=True)
    for name, body in files.items():
        assert Path(name).name == name
        (work / name).write_bytes(body)
    return work


def campaign(key, filename, files, cmds):
    fast, full = cmds
    work = stage(key, files)
    args = ["kmutate", filename, "--root", ".", "--jobs", "2", "--max", "40",
            "--seed", "1", "--timeout", "60", "--fast", fast, "--run", full,
            "--out", "../mutants.tsv"]
    table = work.parent / "mutants.tsv"
    table.unlink(missing_ok=True)
    proc = subprocess.run(args, cwd=work, text=True, capture_output=True)
    (work.parent / "sweep.log").write_text(proc.stdout + proc.stderr)
    if proc.returncode not in (0, 1) or not table.is_file():
        raise RuntimeError((key, proc.returncode, (proc.stdout + proc.stderr)[-1300:]))
    with table.open() as handle:
        rows = list(csv.DictReader(handle, delimiter="\t"))
    assert 0 < len(rows) <= 40 and all(r["file"] == filename for r in rows), key
    bad = [r for r in rows if r["result"] != "refused"]
    assert all(r["result"] == "SURVIVED" for r in bad), (key, bad)
    assert proc.returncode == int(bool(bad)), (key, proc.returncode)
    result = dict(compiler=os.environ["K_PIN"], files=inputs(files), command=args,
                  inputs_sha256=record(os.environ["K_PIN"], files, cmds),
                  seeded=len(rows), refused=len(rows)-len(bad))
    add_counts(result, proc.stdout + proc.stderr)
    return result, bad


def add_counts(result, log):
    stages = re.search(r"the fast command refused (\d+); the whole command ran on the other (\d+)", log)
    if stages:
        fast, full = map(int, stages.groups())
        assert fast + full == result["seeded"] and fast <= result["refused"]
        result.update(fast_refused=fast, full_runs=full)


def targeted(key, files, edits):
    """Verify the clean control once, then stop each fault at its first failed test."""
    work = stage("targeted/" + key, files)
    src = work / "mutated.lsrk"
    laser = os.environ["LASER"]

    def compare(body):
        src.write_bytes(body)
        subprocess.run([laser, "build", src.name, "--target=wasm32", "--dev", "--lean"],
                       cwd=work, check=True, stdout=subprocess.DEVNULL, timeout=90)
        result = subprocess.run(["node", "wasm.cjs", "mutated.wasm"], cwd=work,
                                capture_output=True, text=True, timeout=90)
        if result.returncode == 0:
            assert int(result.stdout) > 0
            return True
        # Build errors, missing exports and failed invocations are never
        # counted as test refusals. Require a named assertion in a real test.
        assert "ERR_ASSERTION" in result.stderr and "laser_test_" in result.stderr, result.stderr[-500:]
        return False

    def body(source):
        return files["prefix"] + source + b"\n" + test_exports(files["tests"])

    source = files["source"]
    assert compare(body(source)), key
    counts = {}
    for name, (old, new) in edits.items():
        start, end = 0, len(source)
        if not key.startswith("core/"):
            start = source.index(("pub fn gv_" + name + "(").encode())
            end = source.find(b"\n@export_abi", start)
            if end < 0:
                end = len(source)
        part = source[start:end]
        assert part.count(old.encode()) == 1, (key, name)
        mutant = body(source[:start] + part.replace(old.encode(), new.encode()) + source[end:])
        if not compare(mutant):
            counts[name] = dict(failed=1, exit=1, stage="wasm32")
            continue
        import laser_report
        proc = subprocess.run([laser, "test", src.name, "--json"], cwd=work,
                              text=True, capture_output=True, timeout=3600)
        assert proc.returncode == 1, (key, name, proc.stderr[-500:])
        report = laser_report.check(json.loads(proc.stdout), src.name, fault=True)
        counts[name] = dict(failed=report["failed"], exit=1, stage="native")
    return counts


def original(group, name, folder=None):
    """Bytes used by one original sweep, including the generated vector subset."""
    folder = folder or TARGET / ("vulkan_" + group)
    files = {"source": (ROOT / group / (name + ".lsrk")).read_bytes()}
    if group == "core":
        files["prefix"] = (folder / (name + ".prefix")).read_bytes()
        files["tests"] = (folder / (name + ".tests")).read_bytes()
    elif group == "workers":
        cache = name in ("cache", "messages")
        files["prefix"] = (folder / "cache.prefix").read_bytes() if cache else b""
        files["tests"] = (folder / (("cache" if cache else name) + ".tests")).read_bytes()
        if cache:
            other = "cache.lsrk" if name == "messages" else "messages.lsrk"
            files[other] = (ROOT / group / other).read_bytes()
    else:
        files["prefix"] = (folder / "prefix").read_bytes()
        files["tests"] = (folder / "tests").read_bytes()
    return files


def history(key):
    entry = json.loads((ROOT / "oracle/sweep-history.json").read_text()).get(key)
    if entry:
        checksum = entry.pop("sha256")
        if fingerprint(entry) != checksum:
            raise ValueError(f"{key}: invalid historical record")
    return entry


def historical(key, saved, files):
    old = history(key)
    if not old or not saved or "files" in saved:
        return False
    if saved["compiler"] != old["compiler"] or fingerprint(saved) != old["report"]:
        raise ValueError(f"{key}: historical result or compiler changed")
    return same_inputs(key, old["files"], inputs(files))


def same_inputs(key, before, after):
    changed = {p for p in before.keys() | after.keys() if before.get(p) != after.get(p)}
    if changed and all(p.endswith((".py", ".cjs")) for p in changed):
        raise ValueError(f"{key}: replay script changed alone, cannot reuse the old result")
    return not changed


def matches(key, saved, files, cmds):
    if not saved or "files" not in saved or not same_inputs(key, saved["files"], inputs(files)):
        return False
    equivalent = saved["equivalent"]
    count = equivalent if isinstance(equivalent, int) else len(equivalent)
    if not (0 < saved["seeded"] <= 40 and saved["refused"] + count == saved["seeded"]):
        raise ValueError(f"{key}: inconsistent mutation counts")
    entry = saved["command"]
    if entry[entry.index("--jobs")+1] != "2" or entry[entry.index("--max")+1] != "40":
        raise ValueError(f"{key}: unexpected sweep limits")
    if entry[entry.index("--fast")+1] != cmds[0] or entry[entry.index("--run")+1] != cmds[1]:
        raise ValueError(f"{key}: recorded commands differ")
    if saved["inputs_sha256"] != record(saved["compiler"], files, cmds):
        raise ValueError(f"{key}: sweep command or compiler changed without new vectors")
    return True


def reuse(key, saved):
    # Compiler upgrades alone do not authorize a sweep. Explicitly retain
    # old counts as historical evidence until the coordinated freeze.
    status = "archived" if saved["compiler"] != os.environ["K_PIN"] else "verified"
    print("sweep", key, status, saved["compiler"][:8], flush=True)


def explicit(key, files, edits):
    """Check the exact vector loan and fault definitions before running any mutants."""
    old = history(key)
    target = TARGET / "vulkan_faults" / "targeted" / key / "result.json"
    if old and old["files"] == inputs(files) and "targeted" in old:
        saved = old["targeted"]
        if saved["edits"] == fingerprint(edits):
            reuse("explicit/" + key, saved)
            return saved
    files = dict(files, **{"wasm.cjs": (ROOT / "oracle/wasm.cjs").read_bytes()})
    scripts = {"runner": digest(Path(__file__).read_bytes()),
               "report": digest((ROOT / "oracle/laser_report.py").read_bytes())}
    spec = dict(files=inputs(files), edits=fingerprint(edits), scripts=scripts)
    unit = key.split("/")[1]
    report = ROOT / ("evidence.json" if key.startswith("core/") else "targeted-evidence.json")
    checked_in = json.loads(report.read_text()).get("explicit_records", {}).get(unit) if report.exists() else None
    for saved in (checked_in, json.loads(target.read_text()) if target.exists() else None):
        if not saved:
            continue
        if same_inputs(key, saved["files"], spec["files"]) and saved["edits"] == spec["edits"]:
            if saved["scripts"] != scripts:
                raise ValueError(f"{key}: targeted script changed alone")
            if fingerprint({k:v for k,v in saved.items() if k!="sha256"}) != saved["sha256"]:
                raise ValueError(f"{key}: damaged targeted result")
            reuse("explicit/" + key, saved)
            return saved
    result = dict(**spec, compiler=os.environ["K_PIN"], results=targeted(key, files, edits))
    result["sha256"] = fingerprint(result)
    target.write_text(json.dumps(result, indent=2) + "\n")
    return result
