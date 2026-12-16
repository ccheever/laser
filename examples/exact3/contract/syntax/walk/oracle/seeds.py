"""Require executable counterexamples for named faults on the frozen inputs."""
from pathlib import Path
import subprocess,os
group=Path(__file__).resolve().parents[1]
if Path("compiler-pin").exists() and os.environ.get("KPORT"):
    assert Path("compiler-pin").read_bytes()==(Path(os.environ["KPORT"])/"compiler-pin").read_bytes(),"Compiler changed during run. Rebuild before mutation checks."
src=Path("cases.lsrk").read_text()
seeds=[
 ("empty","single!=CS_NONE or index!=CS_NONE","single!=CS_NONE and index!=CS_NONE"),
 ("order","return edges[lo+at]","return edges[lo]"),
 ("spelling","text.eq_at(pos, needle)","false"),
 ("padding","if mutable and tag!=3","if tag!=3"),
 ("fixed_limit","if at!=CS_NONE and at>=2:", "if at!=CS_NONE and at>2:"),
 ("fixed_recovery","if not reverse: cur.front=at", "if reverse: cur.front=at"),
 ("opposite","if reverse:","if false:"),
 ("match","if at==1: return cs_walk_cell(slot: s+3","if at==0: return cs_walk_cell(slot: s+3"),
 ("arm","names: as_u32(cells[at+2])","names: CS_NONE"),
 ("gate","if gate!=CS_NONE: return cs_walk_cell","if false: return cs_walk_cell"),
 ("attr","cs_walk_start(id: attr, rows:)+1","cs_walk_start(id: attr, rows:)"),
 ("template","cs_walk_tag(id: part, rows:)==1","cs_walk_tag(id: part, rows:)==0"),
 ("arrow","arrow.binds=CsBinds(names: as_u32(cells[s])","arrow.binds=CsBinds(names: CS_NONE"),
 ("slot","item.edge=true","item.edge=false"),
 ("preorder","let half=(n-base)/2","let half=(n-base)/3"),
 ("stack","if n>=stack.len:","if n+1>=stack.len:"),
 ("step","as_u32(cells[end-1])","as_u32(cells[end-2])"),
 ("component","if kind==39:","if kind==38:"),
 ("capability","if kind==98:","if kind==97:"),
 ("map","rows:, cells:)==0: continue","rows:, cells:)!=0: continue"),
 ("map_stable","right=cs_walk_compare(a: src[from+i], b: src[from+j], rows:, cells:)>0","right=cs_walk_compare(a: src[from+i], b: src[from+j], rows:, cells:)>=0"),
 ("map_copy","  if in_scratch:\n    for i in 0..<n:","  if false:\n    for i in 0..<n:"),
 ("map_scratch","if ranges[list*2+1]-ranges[list*2]>scratch.len: return false","if ranges[list*2+1]-ranges[list*2]>=scratch.len: return false"),
 ("margin_map","ty==173 or ty==174 or","ty==173 or"),
 ("write_map"," or ty==186:",":"),
 ("occurrence","for i in 0..<4:\n    if cells[u+i]","for i in 0..<5:\n    if cells[u+i]"),
 ("empty_source","line: 1, col: 1, end_col: 1","line: 2, col: 1, end_col: 1"),
 ("source_cmp","if cells[x]>cells[y]: return 1","if false: return 1"),
 ("source","cells[cs_walk_start(id: key, rows:)+3]","cells[cs_walk_start(id: key, rows:)+2]"),
 ("replies","replies.len%5!=0","replies.len%5==0"),
 ("reply_surplus","replies.len/5!=requests.len","replies.len/5<requests.len"),
 ("list_exact","if len>stack.len-top:", "if len>=stack.len-top:"),
 ("list_full","if len>stack.len-top:", "if false:"),
 ("request_limit","n>=requests.len","n+1>=requests.len"),
 ("maps_limit","if m+1>=maps.len","if m+2>=maps.len"),
 ("opaque_map","right: reply>0","right: reply>=0"),
 ("opaque_last","        if reply!=0:\n","        if reply==0:\n"),
 ("opaque_scratch","scratch.len<n:","scratch.len<n-1:"),
 ("dispatch","if at>=count: return CS_NONE","if at>count: return CS_NONE"),
]
def execute(name,code):
    folder=Path("faults")/name
    folder.mkdir(parents=True,exist_ok=True)
    (folder/"changed.lsrk").write_text(code)
    with (folder/"run.log").open("w") as log:
        proc=subprocess.run(["bash","-ec",'source "$1" changed.lsrk','seed',str(group/'oracle/fast.sh')],cwd=folder,stdout=log,stderr=subprocess.STDOUT)
    if not (folder/"trial").exists():raise RuntimeError(name,(folder/"run.log").read_text()[-500:])
    return proc.returncode
assert execute('reference',src)==0
for name,a,b in seeds:
    assert src.count(a)==1,(name,a,src.count(a))
    status=execute(name,src.replace(a,b))
    assert status==1,(name,status)
    print("rejected",name,flush=True)
