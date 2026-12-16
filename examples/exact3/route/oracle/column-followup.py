"""Replay the exact surviving edits, including repeated operators on one line."""
import csv, os, random, runpy, shutil, subprocess
from pathlib import Path

work=Path(os.environ["S"])/"columns"
root=Path("oracle/column-sweeps")
src=Path("shared/settled.lsrk").read_text()
base=(work/"route.lsrk").read_text()
assert base.endswith(src)
guards=Path("oracle/column_guards.lsrk").read_text().split("\n",1)[1]
header,request=guards.split("pub fn test_route_column_request")
request="pub fn test_route_column_request"+request

# kmutate records line numbers but omits the byte column. Recover it from
# the deterministic selection order and check every field before replaying.
faults=runpy.run_path(shutil.which("kmutate"))["faults"](src)
rng=random.Random(1)
picked=[]
for group in (1,2,3):
    items=[f for f in faults if f[0]==group]
    rng.shuffle(items)
    picked.extend(items)
ordered=sorted(enumerate(picked[:40]),key=lambda x:src.count("\n",0,x[1][1]))
with (root/"settled.tsv").open() as f:
    rows=list(csv.DictReader(f,delimiter="\t",quoting=csv.QUOTE_NONE))
assert len(rows)==len(ordered)==40
labels=[]
# Keep the original positive controls. Each negative control gets private
# names so all edits can run independently in one three-arm test build.
program=base+guards
for (i,(cls,a,b,replacement)),row in zip(ordered,rows):
    line=src.count("\n",0,a)+1
    assert (str(line),str(cls),src[a:b].strip(),replacement.strip() or "(removed)")==tuple(
        row[k] for k in ("line","class","was","became"))
    if row["result"]!="SURVIVED" or (line==19 and src[a:b]=="<"):
        continue
    test="header" if line<=21 else "request"
    witness=header if test=="header" else request
    name="test_route_column_"+test
    suffix=f"_m{i}"
    change=src[:a]+replacement+src[b:]+witness.replace("pub fn "+name,"fn witness"+suffix)
    for symbol in ("rtColumnWords","route_layout_columns","route_project_columns"):
        change=change.replace(symbol,symbol+suffix)
    program+=change+f"\npub fn test_reject{suffix}() -> bool:\n  facets no_gc, fuel\n  return not witness{suffix}()\n"
    labels.append(f"settled-{line} m{i} refused by {name}")
target=work/"column_followup.lsrk"
target.write_text(program)
run=subprocess.run([os.environ["LASER"],"test",target],text=True,capture_output=True)
log=run.stdout+run.stderr
(work/"followup.log").write_text(log)
n=program.count("pub fn test_")
assert run.returncode==0 and f"{n}/{n} passed" in log,log[:2000]
print(*labels,sep="\n")
