"""Recheck individual surviving changes on the unmodified Wasm ABI."""
import csv,subprocess,hashlib
from check import *

def verify():
    dest=work/"counterexamples"
    dest.mkdir(exist_ok=True)
    for name in ["inventory","units","text","digest","tree_digest","unit_controls","types"]:
        shutil.copy(work/(name+".lsrk"),dest)
    source=(work/"receipts.lsrk").read_text()
    cmd=["node","oracle/edges.js"]
    trials=int(run(cmd+[work/"receipts.wasm"],root))
    result={"checks":trials,"refused":[],"unresolved":[]}
    archive=Path("oracle/sweeps")
    # Sweep digests already cover all staged files, vectors and the pin.
    # This second check additionally depends on the specific seeded edits.
    digest=hashlib.sha256()
    for p in [Path("oracle/edges.py"),Path("oracle/edges.js"),*sorted(archive.glob("*.tsv")),*sorted(archive.glob("*.sha256"))]:
        digest.update(p.name.encode()+p.read_bytes())
    result["sha256"]=digest.hexdigest()
    record=archive/"edges.json"
    if record.is_file():
        old=json.loads(record.read_text())
        if old["sha256"]==result["sha256"] and old["checks"]==trials and not old["unresolved"]:
            return old
    for path in sorted(archive.glob("*.tsv")):
        for fault in csv.DictReader(path.open(),delimiter="\t"):
            if fault["result"]!="SURVIVED": continue
            label=fault["file"]+"@"+fault["line"]+" "+fault["was"]+" -> "+fault["became"]
            before=Path(fault["file"]).read_text().splitlines()[int(fault["line"])-1]
            assert before.strip()==fault["source"].strip()
            if before.count(fault["was"])!=1:
                result["unresolved"].append(label)
                continue
            after=before.replace(fault["was"],fault["became"])
            # Use the fragment offset, including when an identical guard
            # occurs in another file of the joined source.
            fragments=[]
            for name in Path("order").read_text().splitlines():
                lines=Path(name).read_text().splitlines()
                if name==fault["file"]:
                    lines[int(fault["line"])-1]=after
                fragments.extend(l for l in lines if not l.startswith('from "'))
            prefix="".join(line+"\n" for line in source.splitlines() if line.startswith('from "'))
            trial=prefix+"\n".join(fragments)+"\n"
            assert len(trial.splitlines())==len(source.splitlines())
            assert [(a,b) for a,b in zip(source.splitlines(),trial.splitlines()) if a!=b]==[(before,after)]
            (dest/"trial.lsrk").write_text(trial)
            run([laser,"build","trial.lsrk","--dev","--lean","--target=wasm32","-o","trial.wasm"],dest)
            p=subprocess.run(cmd+[dest/"trial.wasm"],text=True,capture_output=True)
            assert p.returncode==0 or "AssertionError" in p.stderr,p.stderr
            result["refused" if p.returncode else "unresolved"].append(label)
    result["command"]="laser build trial.lsrk --dev --lean --target=wasm32 -o trial.wasm && node $GROUP/oracle/edges.js trial.wasm"
    record.write_text(json.dumps(result,indent=2)+"\n")
    return result

if __name__=="__main__": print(verify())
