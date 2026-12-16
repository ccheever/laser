"""Reuse the unchanged sample and refresh only named, changed K files."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import sweep
import prior
import seam_sample
import bridge
from run import compiler_pin, scratch

group=Path(__file__).resolve().parents[1]
def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def verified():
    digest=json.loads((group/"mutation.json").read_text())
    assert digest["sample"]==sha(group/"mutation-sample.tsv")
    assert digest["compiler"]==compiler_pin()
    for mode in ("owner","arena","replay"):
        assert digest[mode] in (prior.fingerprint(mode),sweep.fingerprint(mode)),"changed "+mode+" inputs"
    assert digest["sources"]=={p.name:sha(p) for p in [*sweep.members,group/"storage.lsrk",group/"buffer.lsrk"]}
    return digest

def main():
    old=json.loads((group/"mutation.json").read_text())
    paths=[group/"buffer.lsrk",group/"storage.lsrk",*sweep.members]
    names={p.name for p in paths}
    selected=set(sys.argv[1:])
    for name in bridge.sessions:
        path=name+".lsrk"
        if path in selected:
            selected.remove(path)
            old_session=group/"oracle"/(name+".json")
            if old_session.exists():
                assert json.loads(old_session.read_text())["program"]!=seam_sample.fingerprint(name)["program"],path
            seam_sample.sample(name)
        else:
            seam_sample.verify(name)
    assert selected<=names
    current={p.name:sha(p) for p in paths}
    changed={p for p,v in current.items() if old["sources"].get(p)!=v}
    selected.update(changed)
    if not selected:
        verified()
        print("Reused unchanged sample",old["compiler"],len(paths),"files")
        return
    rows=(group/"mutation-sample.tsv").read_text().splitlines()
    assert old["sample"]==sha(group/"mutation-sample.tsv")
    hashes={mode:sweep.fingerprint(mode) for mode in ("owner","arena","replay")}
    bad=[]
    for p in paths:
        if p.name not in selected: continue
        mode={"buffer.lsrk":"owner","storage.lsrk":"arena"}.get(p.name,"replay")
        assert p.name in changed,"unchanged "+p.name
        output=scratch/(p.stem+".tsv")
        env=dict(os.environ,ITEMIZE_ENGINE=str(group.parent))
        fast="python3 oracle/sweep.py "+mode
        # The fast stage tests the affected unit. A survivor also runs
        # through all the other K checks with the committed data.
        code=subprocess.run(["kmutate",p.name,"--root",".","--jobs","2","--max","40",
            "--fast",fast,"--run",fast+" && python3 oracle/sample.py confirm",
            "--out",output],cwd=group,env=env).returncode
        if code: bad.append(p.name)
        rows=[r for r in rows if not r.startswith(p.name+"\t")]+output.read_text().splitlines()[1:]
    (scratch/"mutation-sample.tsv").write_text("\n".join(rows)+"\n")
    assert not bad,bad
    assert all(v==sweep.fingerprint(m) for m,v in hashes.items())
    data=dict(hashes,compiler=compiler_pin(),sources=current,sample=sha(scratch/"mutation-sample.tsv"))
    (scratch/"mutation.json").write_text(json.dumps(data,indent=2)+"\n")

if __name__=="__main__":
    if sys.argv[1:]==["confirm"]:
        if sweep.check(False) or sweep.check(True): sys.exit(1)
        subprocess.run(["python3","oracle/sweep.py","owner"],check=True)
    else: main()
