"""Check fixed Rust results before running any new mutation campaign."""
import csv
import json
import os
from pathlib import Path
import re

import fault_run as faults

def campaign(s, sources):
    saved = Path("oracle/sweeps.json")
    previous = json.loads(saved.read_text()) if saved.exists() else {}
    current = {}
    with Path("mutation-survivors.tsv").open() as f:
        allowed = list(csv.DictReader(f, delimiter="\t"))
    for filename in sources:
        if filename == "processor.lsrk":
            continue  # The lead's group.py checks the unchanged numeric unit.
        name = Path(filename).stem
        key = "processor/" + name
        if name == "record":
            units = sources
            siblings = ["processor_sample.lsrk", "processor_record.lsrk"]
        else:
            units = ["processor.lsrk", filename]
            siblings = []
        files = {f:Path(f).read_bytes() for f in units}
        for f in siblings:
            files[f] = (s / f).read_bytes()
        entries = re.findall(r"pub fn (gv_\w+)", Path(filename).read_text())
        if name == "observations":
            entries.append("gv_processor_observation_loans")
        tests = (s / "tests").read_text().split("\n\n")
        selected = [t for t in tests if t.startswith("fn gv_word(") or any(e in t for e in entries)]
        files["tests"] = faults.test_exports(("\n\n".join(selected)+"\n").encode())
        files["wasm.cjs"] = Path("../oracle/wasm.cjs").read_bytes()
        cmds = faults.commands("cat "+" ".join(units)+" tests > mutated.lsrk && ")
        cache = faults.TARGET / "vulkan_faults" / key / "result.json"
        for record in [previous.get(filename), json.loads(cache.read_text()) if cache.exists() else None]:
            if record and faults.matches(key, record, files, cmds):
                faults.reuse(key, record)
                break
        else:
            print("sweep", key, flush=True)
            record, survived = faults.campaign(key, filename, files, cmds)
            record["equivalent"] = [{k:r[k] for k in ("file","line","was","became","source")} for r in survived]
            cache.write_text(json.dumps(record, indent=2)+"\n")
        current[filename] = record
    for filename, record in current.items():
        listed = [r for r in allowed if r["file"] == filename and r["reason"].strip()]
        assert [{k:v for k,v in r.items() if k != "reason"} for r in listed] == record["equivalent"], record["equivalent"]
    saved.write_text(json.dumps(current, indent=2)+"\n")
    return current
