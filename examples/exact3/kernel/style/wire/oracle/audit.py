"""Keep successful mutation runs tied to the exact replay input."""
from pathlib import Path
import csv, json, os
from fingerprint import inputs

here = Path(__file__).resolve().parent

def sweeps(key):
    path = here / "sweeps"
    record = path / "inputs.json"
    if not record.exists() or json.loads(record.read_text()) != key:
        return {"current": False}
    result = {}
    with (here.parent / "mutation-survivors.tsv").open() as f:
        explanations = list(csv.DictReader(f, delimiter="\t"))
    for name in (here.parent / "SOURCES.txt").read_text().splitlines():
        with (path / (name + ".tsv")).open() as f:
            rows = list(csv.DictReader(f, delimiter="\t"))
        assert len(rows) == 40
        same = 0
        for row in rows:
            assert row["file"] == name
            if row["result"] == "refused":
                continue
            assert row["result"] == "SURVIVED", row
            same += 1
            change = row["was"] + " -> " + row["became"]
            assert any(e["file"] == name and e["line"] == row["line"]
                       and e["change"] == change and e["reason"]
                       for e in explanations), row
        result[name] = dict(seeded=len(rows),refused=len(rows)-same,equivalent=same)
    return dict(current=True,files=result)


def fault_tests(wire, c, writers):
    body, fixture = wire["code"](), wire["tests"]()
    key = inputs(body, fixture)
    c.stage["mutation_inputs"] = key
    c.stage["kmutate"] = sweeps(key)
    saved = here / "seeded.json"
    if saved.exists() and os.environ.get("KS_FORCE_FAULTS") != "1":
        data = json.loads(saved.read_text())
        if data["inputs"] == key:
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
