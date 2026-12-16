"""One fast, fixed-vector replay per changed shared or adapter implementation."""
from pathlib import Path
import csv
import json
import sys

import fault_run as run

root = run.ROOT
DRIVERS = {"runtime", "submit", "rules", "lifetime", "probe", "audit", "model",
           "note", "device", "instance", "bootstrap", "dispatch"}


def recipe(name):
    files = {"shared.lsrk": (root / "shared.lsrk").read_bytes()}

    def add(path):
        path = root / path
        files[path.name] = path.read_bytes()

    if name in DRIVERS:
        add("adapter/" + name + ".lsrk")
        add("oracle/wasm.cjs")
        stage = run.TARGET / ("vulkan_" + name)
        add(stage / "tests")
        prefix = ""
        if name in ("audit", "note", "runtime", "dispatch"):
            add(stage / "prefix")
            prefix = "prefix "
        if name in ("probe", "lifetime", "runtime"):
            add("shared/" + {"probe":"adapter","lifetime":"context","runtime":"provider"}[name] + ".lsrk")
        if name == "runtime":
            assemble = "(head -1 runtime.lsrk && cat prefix && tail -n +2 runtime.lsrk && cat tests)"
        else:
            assemble = f"cat {prefix}{name}.lsrk tests"
        cmds = run.commands(assemble + " > replay.lsrk && ", "replay")
    elif name == "reason":
        for path in ("adapter/reason.lsrk", "shared/native_result.lsrk",
                     "adapter/oracle/native-vectors", "adapter/oracle/render.cjs"):
            add(path)
        add(run.TARGET / "vulkan_result/prefix")
        cmds = run.commands("cat prefix reason.lsrk > render.lsrk && ", "render", render=True)
    else:
        add(f"shared/{name}.lsrk")
        add(f"shared/{name}_tests.lsrk")
        add("oracle/wasm.cjs")
        cmds = run.commands("", name + "_tests")
    return files, cmds


def campaign(name):
    group = "adapter" if name in DRIVERS or name == "reason" else "shared"
    key = group + "/" + name
    report = root / (f"adapter/{name}-sweep.json" if name in DRIVERS else "shared/sweeps.json")
    data = json.loads(report.read_text()) if report.exists() else {}
    files, cmds = recipe(name)
    saved = data.get(name)
    if run.historical(key, saved, files) or run.matches(key, saved, files, cmds):
        run.reuse(key, saved)
        return True
    result, bad = run.campaign(key, name + ".lsrk", files, cmds)
    survivors = [(r["line"], r["was"], r["became"], r["result"], r["source"]) for r in bad]
    allowed = report.parent / "mutation-survivors.tsv"
    accepted = []
    if allowed.exists():
        with allowed.open() as handle:
            for row in csv.DictReader(handle, delimiter="\t"):
                if row["file"] == name + ".lsrk" and row["reason"].strip():
                    accepted.append((row["line"], row["was"], row["became"], "SURVIVED", row["source"]))
    if sorted(accepted) != sorted(survivors):
        raise ValueError((key, "unresolved mutations", survivors))
    result["equivalent"] = survivors
    data[name] = result
    report.write_text(json.dumps(data, indent=2, sort_keys=True) + "\n")
    print("sweep", name, result["refused"], result["seeded"], flush=True)
    return True


if __name__ == "__main__":
    for unit in sys.argv[1:]:
        campaign(unit)
