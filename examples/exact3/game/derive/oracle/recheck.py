"""Repeat each surviving kmutate edit against the widened suite in scratch."""
from pathlib import Path
import csv,os,sys,shutil,subprocess as sp,tempfile
root=Path.cwd()
folder=Path(os.environ["TMPDIR"])
def run(copy,small,name):
    cmd=["./check.sh","sweep"]+(["small"] if small else [])
    if name.startswith("shared/"):
        cmd=["./check.sh","shared-sweep"]+(["core"] if name=="shared/gdr_core" else [])
    p=sp.run(cmd,cwd=copy,capture_output=True,text=True)
    if p.returncode:
        if "Error: laser_test_" in p.stderr: return "refused"
        if "TimeoutExpired" in p.stderr: return "timeout"
        print(p.stderr[:800],file=sys.stderr)
        return "build-error"
    return "accepted"
for spec in sys.argv[1:]:
    name,*selected=spec.split(":")
    small=name not in ("evolve","codec")
    with tempfile.TemporaryDirectory(dir=folder) as tmp:
        dest=Path(tmp)/"copy"
        shutil.copytree(root,dest)
        assert run(dest,small,name)=="accepted"
        with (folder/f"{Path(name).name}.tsv").open() as f:
            variants=list(csv.DictReader(f,delimiter="\t"))
        for i,row in enumerate(variants):
            if row["result"]!="SURVIVED" or (selected and str(i+1) not in selected): continue
            p=Path(row["file"])
            lines=p.read_text().splitlines()
            n=int(row["line"])-1
            if lines[n].strip()!=row["source"] and name=="evolve" and n>=51: n+=10
            assert lines[n].strip()==row["source"],(n,lines[n],row)
            old,new=row["was"],row["became"]
            if new=="(removed)": new=""
            # kmutate's TSV omits the changed column. Try every matching
            # operator when the condition contains the same token twice.
            before,sep,rest=lines[n].partition(": return")
            for j in range(len(before)):
                if not before.startswith(old,j): continue
                if old in ("or","and","not") and before[j-1] not in " (": continue
                if name.startswith("shared/") and old.isdigit() and ((j and before[j-1].isalnum()) or before[j+len(old):j+len(old)+1].isalnum()): continue
                mutant=before[:j]+new+before[j+len(old):]+sep+rest
                (dest/p).write_text("\n".join(lines[:n]+[mutant]+lines[n+1:])+"\n")
                print(name,i+1,n+1,j,run(dest,small,name),mutant.strip(),sep="\t",flush=True)
