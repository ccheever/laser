"""Reuse an unchanged campaign with its original compiler, never relabel it."""
from pathlib import Path
import csv
import json
import fault_run as run

ROOT = run.ROOT


def recipe(group, stem, original):
    files = original.copy()
    filename = stem + ".lsrk"
    files[filename] = files.pop("source")
    files["tests"] = run.test_exports(files["tests"])
    files["wasm.cjs"] = (ROOT / "oracle/wasm.cjs").read_bytes()
    units = "cache.lsrk messages.lsrk" if group == "workers" and stem in ("cache", "messages") else filename
    return files, run.commands(f"cat prefix {units} tests > mutated.lsrk && ")


def published(group, stem):
    folder = ROOT if group == "core" else ROOT / group
    path = folder / "evidence.json"
    if not path.is_file():
        return None
    data = json.loads(path.read_text())
    if group == "core":
        return data.get("kmutate", {}).get(stem)
    if group == "workers":
        return data.get("mutations", {}).get(stem)
    return data.get("mutations")


def previous(group, stem):
    """Resolve every original unit here, including the existing worker hook."""
    key = group + "/" + stem
    files = run.original(group, stem)
    old = json.loads((ROOT/"oracle/previous-sweeps.json").read_text()).get(key)
    if run.historical(key, old, files):
        run.reuse(key, old)
        return {**old["results"], "compiler":old["compiler"], "inputs_sha256":old["inputs_sha256"]}

    filename = stem + ".lsrk"
    files, cmds = recipe(group, stem, files)
    path = run.TARGET/"vulkan_faults"/key/"result.json"
    for saved in (published(group, stem), json.loads(path.read_text()) if path.exists() else None):
        if run.matches(key, saved, files, cmds):
            run.reuse(key, saved)
            return saved
    result, bad = run.campaign(key, filename, files, cmds)
    if group in ("core", "workers"):
        assert result["seeded"] == 40, key
    allowed = ROOT/group/"mutation-survivors.tsv"
    if group=="core":
        allowed = ROOT/"mutation-survivors.tsv"
    if group=="workers":
        expected = old["results"]["equivalent"] if old else []
        found = [[r[x] for x in ("file","line","was","became","result","source")] for r in bad]
        assert found == expected, (key, found)
    elif group=="core":
        with allowed.open() as handle:
            justified = {(r["file"],r["line"],r["was"],r["became"]) for r in
                         csv.DictReader(handle, delimiter="\t") if r["reason"].strip()}
        assert all(("core/"+filename,r["line"],r["was"],r["became"]) in justified for r in bad), bad
        found = len(bad)
    else:
        accepted = []
        if allowed.exists():
            with allowed.open() as handle:
                accepted = [[r["line"],r["was"],r["became"],"SURVIVED",r["source"]]
                            for r in csv.DictReader(handle, delimiter="\t") if r["reason"].strip()]
        found = [[r[x] for x in ("line","was","became","result","source")] for r in bad]
        assert sorted(accepted)==sorted(found), (key, found)
    result.update(equivalent=found, timed_out=0)
    if group not in ("core","workers"):
        result["total"] = result["seeded"]
    path.write_text(json.dumps(result,indent=2)+"\n")
    return result
