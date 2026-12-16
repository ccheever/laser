"""Bind the saved history fault sample to the replay that produced it."""
import csv
import hashlib
import json
import os
from pathlib import Path



def proof(history):
    sample=Path("shared/history-sweep.tsv")
    source=Path("shared/gm_history.lsrk")
    lines=source.read_text().splitlines()
    cases=list(csv.DictReader(sample.read_text().splitlines(), delimiter="\t"))
    assert len(cases)==40
    for row in cases:
        assert row["file"]==str(source) and row["result"] in ["refused","SURVIVED"],row
        assert lines[int(row["line"])-1].strip()==row["source"].strip(),row
    files=[*history.modules(),history.vectors,sample,Path("oracle/test_report.py")]
    files.extend(Path("shared",name) for name in ["history.py","history.mjs","history_tests.lsrk","history.rs"])
    hashes={str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in files}
    return dict(compiler=os.environ["K_PIN"],exact3=os.environ["EXACT3_PIN"],
                refused=sum(r["result"]=="refused" for r in cases),faults=len(cases),files=hashes)


def verify(history):
    saved=json.loads(Path("shared/history-proof.json").read_text())
    if saved!=proof(history):
        raise RuntimeError("Presentation history replay or saved mutation inputs changed")
    return dict(refused=saved["refused"],faults=saved["faults"])
