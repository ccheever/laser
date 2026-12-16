"""Check the inputs of the saved kmutate samples, including the whole K join."""
import csv
import hashlib
import json
import re
import os
from pathlib import Path
import runpy
import sys

folder=Path(__file__).resolve().parent
root=folder.parent
engine=root.parent
manifest=root/"mutation-provenance.json"
sample=root/"mutation-sample.tsv"
survivors=root/"mutation-survivors.tsv"

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter="\t"))

def key(row):
    return tuple(row[k] for k in ("file","line","was","became"))

def describe(pin):
    plan=runpy.run_path(str(folder/"stage.py"))
    scripts=["stage.py","owners.rs","sweep.py","replay.lsrk","wasm.mjs"]
    scripts+=["guards.lsrk","guard_faults.py","mutations.py","owner_guards.rs","owner_recheck.py",
              "termination.lsrk","termination.mjs"]
    paths={root/"join.txt",root/"native.txt",folder/"native.txt"}
    paths.update(folder/s for s in scripts)
    paths.update(engine/p for p in plan["support"])
    paths.update(root.glob("*.lsrk"))
    paths.update((engine/"vendor").rglob("*.lsrk"))
    paths.update(folder.glob("vectors/*.bin.gz"))
    # The parent provides the join, byte-literal and vector-record format.
    paths.update(engine/"oracle"/n for n in ("groups.py","section.py","run.py"))
    records=rows(sample)
    equivalent=rows(survivors)
    attempts={}
    for r in records:
        assert r["result"] in ("refused","SURVIVED","timeout"),r
        path=root/r["file"]
        assert path in paths and r["was"] in path.read_text().splitlines()[int(r["line"])-1],r
        file=attempts.setdefault(r["file"],dict(refused=0,SURVIVED=0,timeout=0))
        file[r["result"]]+=1
    timeouts=[key(r) for r in records if r["result"]=="timeout"]
    assert set(timeouts)<={("tailor.lsrk","60",">",">="),("sequence.lsrk","60","phase==2","true"),
                           ("sequence.lsrk","73","phase==3","true")},timeouts
    pending=[r for r in records if r["result"]=="SURVIVED"]
    for r in equivalent:
        assert r["reason"] and key(r) in {key(item) for item in pending}
        pending.remove(next(item for item in pending if key(item)==key(r)))
    assert attempts and all(sum(counts.values())==40 for counts in attempts.values())
    import guard_faults,owner_recheck
    followup=dict(portable=[t[0] for t in guard_faults.faults+guard_faults.phases],
                  native={group:len(getattr(owner_recheck,group)) for group in ("direction","css","scarce")})
    return dict(compiler_pin=pin, followup=followup, sample_sha256=sha(sample),equivalences_sha256=sha(survivors),
                files={str(p.relative_to(engine)):sha(p) for p in sorted(paths)},
                outcomes=attempts, named_equivalences=len(equivalent), followup_cases=len(pending))

def verify(pin):
    saved=json.loads(manifest.read_text())
    actual=describe(pin)
    if actual!=saved:
        old=saved.get("files",{})
        changed=[p for p,h in actual["files"].items() if old.get(p)!=h]
        raise ValueError(f"stale sweep pin, sample or inputs {changed}")
    return dict(manifest_sha256=sha(manifest),outcomes=actual["outcomes"],
                named_equivalences=actual["named_equivalences"],followup_cases=actual["followup_cases"])

if __name__=="__main__":
    # Only import raw results explicitly. A full check never replaces them.
    assert sys.argv[1:]==["--record"]
    base=Path(os.environ["TMPDIR"])/"mutations"
    reports=sorted(base.glob("*/results.tsv"))
    assert reports
    # Compare the actual assembled text around each mutated fragment.
    # Reject mixed versions before replacing any checked-in manifest.
    sys.path.insert(0,str(engine/"oracle"))
    from groups import fragment,members
    import section
    import gzip
    from sweep import groups,owners
    plan=runpy.run_path(str(folder/"stage.py"))
    join="\n".join(fragment(engine/p) for p in plan["support"])+"\n"+"\n".join(fragment(p) for p in members("bidi"))
    for report in reports:
        work=report.parent
        stem=work.name
        name=stem+".lsrk"
        text=(root/name).read_text()
        assert (work/"root"/name).read_text()==text
        actual=(work/"before").read_text()+re.sub(r'^from .+$','',text,flags=re.M).strip()+(work/"after").read_text()
        if stem in owners:
            expected=re.sub(r"^@export_abi\n","",join,flags=re.M).replace("pub fn ","fn ")+"\n"+text
        else:
            section.folder=folder
            section.scratch=work
            expected=join+"\n"+section.replay(dict(probes=groups[stem].split()))[0]
        assert actual==expected,stem
        for f in work.glob("*.bin"):
            assert f.read_bytes()==gzip.decompress((folder/"vectors"/(f.name+".gz")).read_bytes()),f
    import owner_recheck
    for name in ("direction","css","scarce"):
        actual=json.loads((base.parent/(name+"-followup.json")).read_text())
        assert [tuple(v) for v in actual]==getattr(owner_recheck,name),name
    with sample.open("w") as f:
        writer=csv.DictWriter(f,fieldnames="file line class was became result seconds".split(),
                              delimiter="\t",lineterminator="\n",extrasaction="ignore")
        writer.writeheader()
        for report in reports:
            writer.writerows(rows(report))
    manifest.write_text(json.dumps(describe(os.environ["K_PIN"]),indent=2)+"\n")
