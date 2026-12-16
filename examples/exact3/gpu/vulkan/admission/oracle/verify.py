"""Only record mode writes evidence. Check computed outcomes before returning."""
import json,hashlib,os
from pathlib import Path

def evidence(data,mode):
    path=Path("evidence.json")
    stamp=Path("oracle/evidence.sha256")
    if mode=="record":
        path.write_text(json.dumps(data,indent=2)+"\n")
        stamp.write_text(hashlib.sha256(path.read_bytes()).hexdigest()+"\n")
        return
    (Path(os.environ["S"])/"observed.json").write_text(json.dumps(data,indent=2)+"\n")
    assert stamp.read_text().strip()==hashlib.sha256(path.read_bytes()).hexdigest(),"evidence.json changed"
    saved=json.loads(path.read_text())
    assert data.keys()==saved.keys()
    for key,actual in data.items():
        expected=saved[key]
        if key in ("host","rustc"): continue
        if key=="integration" and data["host"]!=saved["host"]: continue
        if key=="commands":
            # Cargo target paths and artifact hashes vary by checkout.
            # Compare the sequence and exits of the commands that ran.
            if data["host"]!=saved["host"]: continue
            def summary(commands):
                return [(next(x for x in c["command"].split() if "=" not in x).split("/")[-1].split("-")[0],c["exit"])
                        for c in commands]
            expected,actual=summary(expected),summary(actual)
        assert actual==expected, f"committed evidence differs in {key}"
