"""Check the actual replay and fallback inputs before counting a saved sweep."""
import csv
import hashlib
import json
import os
from pathlib import Path


def proof():
    table = Path("oracle/pass-sweep.tsv")
    lines = Path("gm_passes.lsrk").read_text().splitlines()
    rows = list(csv.DictReader(table.read_text().splitlines(), delimiter="\t"))
    assert len(rows) == 40
    for row in rows:
        assert row["file"] == "passes/gm_passes.lsrk" and row["result"] == "refused"
        assert row["source"].strip() == lines[int(row["line"]) - 1].strip()
    inputs = [
        "gm_passes.lsrk", "check.sh", "join.txt", "oracle/pass-sweep.tsv",
        "oracle/spec.py", "oracle/vectors", "oracle/replay.lsrk", "oracle/sizes.py",
        "oracle/probe.rs", "oracle/adapter/sizes.rs", "../oracle/group.py",
        "../oracle/test_report.py", "../shared.lsrk", "../vendor/base/007/digest.lsrk",
        "../reports/duration.lsrk",
    ]
    hashes = {path: hashlib.sha256(Path(path).read_bytes()).hexdigest() for path in inputs}
    return dict(compiler=os.environ["K_PIN"], exact3=os.environ["EXACT3_PIN"],
                seed=1, refused=len(rows), files=hashes)


def verify():
    if proof() != json.loads(Path("oracle/pass-proof.json").read_text()):
        raise RuntimeError("Pass sweep inputs changed. Review the recorded faults and rerun the affected replay.")
    return dict(faults=40, refused=40)
