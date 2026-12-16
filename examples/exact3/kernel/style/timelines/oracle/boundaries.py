"""Validate the exact sweep inputs. Retry survivors with private-state checks."""
from pathlib import Path
import csv
import json
import os
import re
import hashlib
import sys
import shutil
import tempfile

sys.path.insert(0, 'oracle')
import check as c
from audit import identify, output
import run as group
from sweep import sweep, modules, files

group_dir = Path("timelines")
here = group_dir / "oracle"
work = c.work = c.target / "timelines-run" / "limits"


def check():
    work.mkdir(parents=True, exist_ok=True)
    # kmutate persists its cache next to its inputs. Keep those writes
    # in a disposable copy, even on a cache miss or an interrupted run.
    root = Path.cwd()
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        for rel in [*files, here/"sweep.json"]:
            if rel == here/"sweep.json" and not rel.exists():
                continue
            dst = Path(tmp) / rel
            dst.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(rel, dst)
        try:
            os.chdir(tmp)
            results = sweep()
            shutil.copyfile(here/"sweep.json", output("sweep.json"))
        finally:
            os.chdir(root)
    assert set(results) == set(modules)
    identify(c)
    c.stage = stage = c.report["rung2"]
    stage["sweep_sha256"] = hashlib.sha256(output("sweep.json").read_bytes()).hexdigest()
    adapter = (here / "time.rs").read_text()
    fragment = adapter[adapter.index("fn convert("):adapter.index("fn read(")]
    limits = work / "limits.rs"
    limits.write_text(fragment + (here / "limits.rs").read_text())
    exe = work / "adapter-limits"
    c.run("rustc", "--edition=2021", "-O", "--test", limits, "-o", exe)
    log = c.run(exe)
    result = re.search(r"test result: ok\. (\d+) passed; 0 failed; 0 ignored;", log)
    assert result and int(result[1]) == limits.read_text().count("#[test]"), log
    stage["adapter_limits"] = int(result[1])
    fixture = (here / "boundaries.lsrk").read_text()
    control = work / "bounds.lsrk"
    body = group.code()
    control.write_text(body + "\n" + fixture)
    stage["control_sha256"] = hashlib.sha256(control.read_bytes()).hexdigest()
    positive = json.loads(c.run(c.laser, "test", control, "--json"))
    assert positive["ok"] and positive["arms"] == c.arms and positive["passed"]
    assert len(positive["entries"]) == 1 and positive["entries"][0]["status"] == "complete"
    wasm = work / "bounds.wasm"
    c.run(c.laser, "build", control, "--release", "--lean", "--target=wasm32", "-o", wasm, "--json")
    tests = json.loads(c.run("node", "oracle/wasm.mjs", wasm))
    assert len(tests) == positive["passed"]
    stage.update(tests=tests, arms=c.arms, counts={})
    with (group_dir/"mutation-survivors.tsv").open() as f:
        explained = {(row["file"], int(row["line"]), row["change"]) for row in
                     csv.DictReader(f, delimiter="\t") if row["reason"]}
    jobs = []
    for file, item in results.items():
        rows = list(csv.DictReader(item["lines"], delimiter="\t"))
        assert 0 < len(rows) <= 40
        counts = stage["counts"][file] = dict(seeded=len(rows), refused=0, equivalent=0)
        src = (group_dir / file).read_text()
        for row in rows:
            assert row["file"] == "timelines/"+file
            if row["result"] == "refused":
                counts["refused"] += 1
                continue
            assert row["result"] == "SURVIVED", row
            n = int(row["line"])
            change = row["was"] + " -> " + row["became"]
            if (file, n, change) in explained:
                explained.remove((file, n, change))
                counts["equivalent"] += 1
                continue
            line = src.splitlines()[n-1]
            assert line.strip() == row["source"], row
            # kmutate gives the line but not the operator column.
            # Refuse every occurrence if a guard repeats the same operator.
            pattern = re.escape(row["was"])
            if row["was"] in ("<",">","<=",">="):
                pattern = r"(?<![<>=])" + pattern + r"(?![<>=])"
            matches = list(re.finditer(pattern,line))
            assert matches and body.count(line+"\n")==1, row
            for match in matches:
                changed = line[:match.start()] + row["became"] + line[match.end():]
                key = file[:-5]+"_"+str(n)+"_"+str(len(jobs))
                path = work / (key+".lsrk")
                path.write_text(body.replace(line+"\n", changed+"\n")+"\n"+fixture)
                jobs.append((key,path))
            counts["refused"] += 1
    assert not explained, explained
    stage["refused_on_retry"] = c.writers.refuse(jobs,c.run,c.laser,c.arms) if jobs else []
    print(stage["counts"], flush=True)


if __name__ == "__main__":
    try:
        check()
    except Exception as exc:
        c.report["failures"].append(repr(exc))
        raise
    finally:
        output("boundaries.json").write_text(json.dumps(c.report,indent=2)+"\n")
