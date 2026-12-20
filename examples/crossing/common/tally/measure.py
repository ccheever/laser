"""Post-review linked calls, stack operations and isolated process peaks."""
import hashlib
import json
import random
import re
import subprocess as sp
import sys
from pathlib import Path

if not __debug__:
    raise RuntimeError("Assertions are required")


def calls(exe):
    text=sp.check_output(["otool","-tvV",exe],text=True)
    table={}
    name=None
    for line in text.splitlines():
        if line.endswith(":"):
            name=line[:-1]
            if name.endswith(("10check_call","10apply_call")):
                name=name[-10:]
            table[name]=[]
        elif name and re.match(r"^[0-9a-f]+\s+",line):
            cols=line.split()
            if cols[1] in ("bl","blr") or ("sp," in line and
                  ("#-" in line or cols[1]=="sub" and cols[2]=="sp,")):
                table[name].append(" ".join(cols))
    names=["packet","packet4","laser_tally","laser_outlined","laser_validate",
           "laser_update","required_calls","tuned","expert_calls","expert"]
    record={n:table["_"+n] for n in names}
    for n in ("check_call","apply_call"):
        record[n]=table[n]
    for n in names:
        count=2 if n in ("packet","packet4","laser_outlined","required_calls","expert_calls") else 0
        assert sum(" bl " in s or " blr " in s for s in record[n])==count,(n,record[n])
    return record


def survey(work):
    folder=work/"results"
    builds=json.loads((folder/"build.json").read_text())
    results={}
    rng=random.Random(25163)
    for p in "AB":
        exe=work/p
        assert hashlib.sha256(exe.read_bytes()).hexdigest()==builds[p]["sha256"]
        rss={name:[] for name in builds[p]["counts"]}
        for _ in range(5):
            names=list(rss)
            rng.shuffle(names)
            for a in names:
                sample=sp.run(["/usr/bin/time","-l",exe,"batch/"+a],capture_output=True,
                              check=True,text=True)
                assert sample.stdout.startswith("batch,"+a+",")
                rss[a].append(int(re.search(r"(\d+)\s+maximum resident set size",sample.stderr)[1]))
        results[p]=dict(image=builds[p]["sha256"],calls=calls(exe),batch_process_peak_bytes=rss)
    (folder/"footprint.json").write_text(json.dumps(results,indent=2)+"\n")


if __name__=="__main__":
    survey(Path(sys.argv[1]).resolve())
