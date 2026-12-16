"""Replay whole tests from the copy kmutate made, including their transitive K calls."""
import os, re, sys, subprocess
from pathlib import Path
target=sys.argv[1]
modules=Path("oracle/modules").read_text().split()
joined="\n".join(Path(f).read_text() for f in modules)
vectors=Path("oracle/vectors.txt").read_text()
window, edges=Path("oracle/boundaries.lsrk").read_text().split("\n",1)
assert vectors.startswith(window+"\n")
joined+="\n"+vectors+"\n"+edges
joined+="\n"+Path("oracle/mutation_cases.lsrk").read_text()
joined=re.sub(r"^(?:@export_abi|from .*)\n","",joined,flags=re.M)
matches=list(re.finditer(r"^(?:pub )?(?:fn|const|record|sum|owner) (\w+)",joined,re.M))
parts={}
for i,m in enumerate(matches):
    assert m[1] not in parts
    parts[m[1]]=joined[m.start():matches[i+1].start() if i+1<len(matches) else None]
prefix={
  "errors":("missing_","typed_error","message_content","provider"),
  "cache":("fifo","order_1","order_8"),
  "blob":("magic","provider"),
  "trie":("bad_index",),
  "types":("fifo",)
}
tests=[name for name in parts if name.startswith("test_jc_") and
       (name[8:].startswith(prefix.get(target,())) or name.startswith("test_jc_edge_"+target) or target=="all")]
assert tests,target
used=set()
stack=tests.copy()
while stack:
    name=stack.pop()
    if name not in used:
        used.add(name)
        stack.extend(n for n in re.findall(r"\b\w+\b",parts[name]) if n in parts)
code="\n".join(v for k,v in parts.items() if k in used)
code+="\npub fn replay_all() -> u32:\n"
code+="".join("\tif not "+t+"(): return "+str(i+1)+"\n" for i,t in enumerate(tests))
code+="\treturn 12345\n"
out=Path(os.environ.get("KMUTATE_ROOT") or os.environ["TMPDIR"]) / ("jc_"+target+"_replay.lsrk")
out.write_text(code)
r=subprocess.run([os.environ["LASER"],"run",out,"--entry","replay_all"],check=True,stdout=subprocess.PIPE,text=True)
if r.stdout.strip()!="12345":raise RuntimeError(tests[int(r.stdout)-1])
