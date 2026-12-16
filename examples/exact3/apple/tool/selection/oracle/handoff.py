"""Exercise the two new exports in isolation with their real K dependencies."""
from hashlib import sha256
import csv
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

name = "handoff.lsrk"
test = "handoff_test.lsrk"
script = Path(__file__).resolve()


def digest(data):
    return sha256(data).hexdigest()


def trial():
    home = Path(os.environ["SELECTION_FOCUS"])
    text = Path(name).read_bytes()
    source = (home/"before").read_bytes() + text + (home/"after").read_bytes()
    Path("page.lsrk").write_bytes(source)
    result = subprocess.run([os.environ["LASER"], "build", "page.lsrk", "--release", "--lean",
                             "--target=wasm32", "-o", "page.wasm"], capture_output=True)
    output = result.stdout + result.stderr
    if result.returncode:
        if b"LSR" not in output and b"K line " not in output:
            raise RuntimeError(output[:700])
        reason = "build refusal"
    else:
        check = subprocess.run(["node", home/"wasm.js", "page.wasm", "2"], capture_output=True)
        output = check.stdout + check.stderr
        if check.returncode and b"laser_test_at_selection_" not in output:
            raise RuntimeError(output[:700])
        reason = "value refusal" if check.returncode else "passed"
    (home/digest(text)).write_bytes(reason.encode()+b"\n"+output)
    print(reason)
    return int(reason != "passed")


def run(program, folder, identity, previous):
    import native_report
    import partition
    original = Path(name).read_text()
    _, hot = partition.split(program, Path(name))
    prefix, suffix = hot.split(original)
    tests = (script.parent/test).read_text()
    native = hot + "\n" + tests
    env = os.environ.copy()
    if env.get("AT_SDKROOT"):
        env["SDKROOT"] = env["AT_SDKROOT"]
    (folder/"handoff_test.lsrk").write_text(native)
    passed = native_report.run(folder, env, "handoff_test.lsrk", 2, log="handoff-native.log")
    wasm = Path("../oracle/wasm.js").read_bytes()
    after = suffix + "\n" + tests.replace("pub fn test_", "@export_abi\npub fn test_")
    key = dict(identity, joined=digest(native.encode()), test=digest(tests.encode()),
               script=digest(script.read_bytes()), wasm=digest(wasm), source=digest(original.encode()),
               providers={p:digest(Path(p).read_bytes()) for p in
                          [*Path("order").read_text().splitlines(), "../types.lsrk", "oracle/vectors.jsonl"]})
    sweep = previous.get("sweep", {})
    with tempfile.TemporaryDirectory(dir=folder) as tmp:
        home = Path(tmp)
        (home/"before").write_text(prefix)
        (home/"after").write_text(after)
        (home/"wasm.js").write_bytes(wasm)
        (home/name).write_text(original)
        env.update(SELECTION_FOCUS=str(home), SELECTION_HANDOFF=str(script))
        subprocess.run([sys.executable, "-B", script], cwd=home, env=env, check=True)
        if sweep.get("key") != key:
            command = ['kmutate', name, '--root', '.', '--jobs', '1', '--max', '40', '--seed', '1',
                       '--out', str(home/'out.tsv'), '--run',
                       '. "$LANE_ROOT/lane-env.sh"; python3 -B "$SELECTION_HANDOFF"']
            proc = subprocess.run(command, cwd=home, env=env, capture_output=True, text=True)
            (folder/"handoff-mutations.log").write_text(proc.stdout + proc.stderr)
            if proc.returncode not in (0, 1):
                raise RuntimeError(proc.stderr[-700:])
            rows = list(csv.DictReader((home/"out.tsv").read_text().splitlines(),
                                       delimiter="\t", quoting=csv.QUOTE_NONE))
            logs = {p.name:p.read_text().splitlines()[0] for p in home.glob("?"*64)}
            if logs.pop(key["source"]) != "passed" or len(logs) != len(rows) or not rows:
                raise ValueError((len(rows), logs))
            sweep = dict(key=key, rows=rows, results=logs)
        (folder/"handoff-sweep.json").write_text(json.dumps(sweep,indent=2)+"\n")
        rows = sweep["rows"]
        results = list(sweep["results"].values())
        survivors = [r for r in rows if r["result"] != "refused"]
        if not rows or len(results)!=len(rows) or results.count("passed")!=len(survivors):
            raise ValueError("inconsistent mutation log")
        # This sole change grows a private loan beyond the seven
        # catalogue entries. A new survivor always needs review.
        reasons = csv.DictReader(Path("mutation-survivors.tsv").read_text().splitlines(), delimiter="\t")
        recorded = {(r["line"], r["was"], r["became"]) for r in reasons
                    if r["file"] == "selection/"+name and r["reason"]}
        for row in survivors:
            change = row["line"], row["was"], row["became"]
            if (row["result"] != "SURVIVED" or change != ("8","7","8") or
                    row["source"].strip() != "var ids: FixedArray[u8, 7]=fixed_new()" or change not in recorded):
                raise ValueError(row)
    print("Handoff", passed, "native and Wasm,", len(rows)-len(survivors), "mutants refused,",
          len(survivors), "equivalent", flush=True)
    return dict(native=passed, wasm=passed, attempted=len(rows), equivalent=len(survivors),
                refused=len(rows)-len(survivors), sweep=sweep)


if __name__ == "__main__":
    sys.exit(trial())
