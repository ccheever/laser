"""Keep successful mutation runs tied to the exact replay input."""
from pathlib import Path
import csv, json, os
from fingerprint import inputs

here = Path(__file__).resolve().parent

def sweeps(key):
    """Distinguish a fresh sweep from an earlier run on the same unit."""
    path = here / "sweeps"
    with (here.parent / "mutation-survivors.tsv").open() as f:
        explanations = list(csv.DictReader(f, delimiter="\t"))
    result = {}
    with (here/"sweeps.tsv").open() as f:
        ledger = {row["file"]: row for row in csv.DictReader(f,delimiter="\t")}
    for record in sorted(path.glob("*.lsrk.json")):
        name=record.stem
        old=json.loads(record.read_text())
        unit="wire/"+name
        assert old["files"][unit]==key["files"][unit], "rerun the edited unit: "+name
        with record.with_suffix(".tsv").open() as f:
            rows=list(csv.DictReader(f,delimiter="\t"))
        assert rows and len(rows)<=40
        same=probes=0
        for row in rows:
            assert row["file"]==name
            assert row["source"].strip()==(here.parent/name).read_text().splitlines()[int(row["line"])-1].strip()
            if row["result"]=="refused":
                continue
            assert row["result"]=="SURVIVED", row
            change=row["was"]+" -> "+row["became"]
            if any(e["file"]==name and e["line"]==row["line"]
                   and e["change"]==change and e["reason"] for e in explanations):
                same+=1
            else:
                probes+=1
        result[name]=dict(seeded=len(rows),refused=len(rows)-same-probes,
                          equivalent=same,refused_after_new_tests=probes,
                          same_replay=old==key)
        for field in ("seeded","refused","equivalent","refused_after_new_tests"):
            assert int(ledger[name][field])==result[name][field],(name,field)
    return result

def fault_tests(wire, c, writers):
    body, fixture = wire["code"](), wire["tests"]()
    key = inputs(body, fixture)
    c.stage["mutation_inputs"] = key
    c.stage["kmutate"] = sweeps(key)
    import runpy, sweep_inputs
    extra = runpy.run_path(str(here/"boundaries/check.py"))["verify"]()
    c.stage["extra_probes"] = dict(passed=extra["passed"], wasm=extra["wasm"], refused=extra["refused"])
    saved = here / "seeded.json"
    if saved.exists() and os.environ.get("KS_FORCE_FAULTS") != "1":
        data = json.loads(saved.read_text())
        if data["inputs"] == key and data["mutations"]["seeded_faults"]["tools"] == sweep_inputs.toolchain():
            result = data["mutations"]
            names = [s.split("\t")[0] for s in (here/"mutations.tsv").read_text().splitlines()]
            assert result["refused"] == names and result["arms"] == c.arms
            assert result["tests"] == c.stage["passed"]
            c.stage["reused_commands"] = data["commands"]
            return result
    start = len(c.stage["commands"])
    result = writers.mutation_pass(here, body, fixture, c.run, c.laser, c.arms, c.work)
    data = dict(inputs=key,mutations=result,commands=c.stage["commands"][start:])
    saved.write_text(json.dumps(data,indent=2)+"\n")
    return result
