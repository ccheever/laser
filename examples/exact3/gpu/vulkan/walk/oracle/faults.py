"""Run against fixed inputs only, including the imported owners."""
import csv
import json
import os
import re
from pathlib import Path
import fault_run as fault


def files_for(g):
    files = {name+".lsrk": (g.S / (name+".lsrk")).read_bytes()
             for name in ["shared", "native_result", "context", "generation", "surface"]}
    rows = Path("oracle/adapter/rows.lsrk").read_bytes()
    unit = (g.S / "unit.lsrk").read_bytes()
    assert unit.startswith(rows)
    files.update({"rows.lsrk": rows, "tail": unit[len(rows):],
                  "tests": fault.test_exports((g.S / "tests").read_bytes()),
                  "wasm.cjs": Path("../oracle/wasm.cjs").read_bytes()})
    return files


def campaign(g):
    files = files_for(g)
    files["loans.cjs"] = Path("oracle/loans.cjs").read_bytes()
    fast, full = fault.commands("cat rows.lsrk tail tests > mutated.lsrk && ")
    cmds = (fast + " && node loans.cjs mutated.wasm", full)
    path = Path("oracle/rows-sweep.json")
    saved = json.loads(path.read_text()) if path.exists() else None
    key = "walk/rows"
    if saved and fault.matches(key, saved, files, cmds):
        result = saved
    else:
        result, bad = fault.campaign(key, "rows.lsrk", files, cmds)
        result.update(equivalent=[{k:v for k,v in r.items() if k not in ("class","seconds")} for r in bad])
        (g.S / path.name).write_text(json.dumps(result, indent=2)+"\n")
    with open("mutation-survivors.tsv") as f:
        recorded = [{k:v for k,v in r.items() if k!="reason"}
                    for r in csv.DictReader(f, delimiter="\t") if r["reason"].strip()]
    assert recorded == result["equivalent"]
    return dict(compiler=result["compiler"], seeded=result["seeded"], refused=result["refused"],
                equivalent=len(recorded), inputs_sha256=result["inputs_sha256"])


def wasm(g, replay):
    files = files_for(g)
    edits = {
        "generation": ("generation.lsrk", "row.generation+1", "row.generation"),
        "context": ("context.lsrk", "row.idle==0", "row.idle!=0"),
        "loss": ("context.lsrk", "result!=-4", "result!=-3"),
        "native": ("native_result.lsrk", "e.native==2", "e.native==3"),
        "surface": ("surface.lsrk", "row.retired=row.chain", "row.retired=chain"),
        "queue_reap": ("tail", "if code!=1:", "if code==0:"),
        "queue_faults": ("tail", "if q[i]>q[0]", "if q[i]>=q[0]"),
        "present": ("tail", "q[3]=q[2]", "q[3]=0"),
        "idle": ("tail", "if status==2 or status==3:", "if status==3:"),
    }
    # Cache the nine explicit controls together. Keep the clean Wasm
    # comparison live even when all mutated inputs match their hashes.
    path = Path("oracle/owner-faults.json")
    spec = dict(compiler=os.environ["K_PIN"], files=fault.inputs(files),
                runner=fault.digest(Path(__file__).read_bytes()), edits=fault.fingerprint(edits))
    saved = json.loads(path.read_text()) if path.exists() else {}
    checksum = saved.pop("sha256", None)
    reuse = saved.get("inputs") == spec
    if reuse:
        assert fault.fingerprint(saved) == checksum and set(saved["refused"]) == set(edits)
    cases = {"clean": files}
    if not reuse:
        cases["control"] = files
    for label,(name, old, new) in edits.items():
        assert files[name].count(old.encode()) == 1
        if reuse:
            continue
        cases[label] = {**files, name:files[name].replace(old.encode(),new.encode())}
    rejected = saved["refused"] if reuse else {}
    start = len(g.commands)
    for label, inputs in cases.items():
        work = g.S / "fault" / label
        work.mkdir(parents=True, exist_ok=True)
        for name, content in inputs.items():
            (work/name).write_bytes(content)
        root = work / "probe.lsrk"
        root.write_bytes(inputs["rows.lsrk"]+inputs["tail"]+inputs["tests"])
        mode = "--release" if label == "clean" else "--dev"
        here = Path.cwd()
        try:
            os.chdir(work)
            build = g.run([g.laser, "build", root, "--target=wasm32", mode, "--lean"], "build-"+label)
        finally:
            os.chdir(here)
        result = g.run(["node", work/"wasm.cjs", work/"probe.wasm"], "probe-"+label,
                       (1,) if label in edits else (0,))
        if label=="control":
            assert int(result) == count
        elif label=="clean":
            loans = int(g.run(["node", "oracle/loans.cjs", work/"probe.wasm"], "loans"))
            count = int(result)
            assert count == replay["tests"]
            proof = re.search(r"LEAN (\d+)/(\d+)",build)
            yes, total = map(int, proof.groups())
        else:
            msg = (g.S / ("probe-"+label+".log")).read_text()
            assert "ERR_ASSERTION" in msg, msg
            rejected[label] = re.search(r"laser_test_\w+", msg)[0]
    if not reuse:
        report = dict(inputs=spec, refused=rejected, commands=g.commands[start:])
        report["sha256"] = fault.fingerprint(report)
        (g.S / path.name).write_text(json.dumps(report, indent=2)+"\n")
    return dict(tests=count, loans=loans, controls="oracle/owner-faults.json", lean=dict(approved=yes,total=total,residual=total-yes), refused=rejected)
