"""Reconcile the linked module proofs with the standalone checks."""
from hashlib import sha256
from collections import Counter
import json
from pathlib import Path
import re

def counts(path,pattern):
    match=re.search(pattern,Path(path).read_text())
    assert match,path
    return tuple(map(int,match.groups()))

verify=r"LEAN CHECKED .*?(\d+)/(\d+) sites Lean-certified"
flat,total,left=counts("joined.native.log",r"(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual")
assert flat>0 and flat+left==total
assert (flat,total)==counts("joined.verify.log",verify)==counts("joined.wasm.log",r"LEAN (\d+)/(\d+)")
approved,sites=counts("graph.native.log",r"LEAN (\d+)/(\d+)")
assert (approved,sites)==counts("graph.wasm.log",r"LEAN (\d+)/(\d+)")
residual=sites-approved
for path in ("graph_abi/graph.rs","libgraph.a","graph.wasm"):
    assert Path(path).stat().st_size>0
header=Path("graph.lsrk").read_text().splitlines()[0]
prefix='from "syntax_fields.lsrk" import '
assert header.startswith(prefix)
paths=["graph.lsrk", *re.findall(r'^from "([^"]+)" import ',Path("graph.lsrk").read_text(),re.M)]
assert "syntax_fields.lsrk" in paths and "session.lsrk" in paths
# verify reports the entry alone. build checks every sibling as well.
# Local calls check explicit preconditions and implicit length limits
# on constrained containers. A call has one site even when it needs
# both checks. Imported calls have no local callee metadata.
proofs={"graph.lsrk":counts("graph.verify.log",verify)}
root=Path("graph.lsrk").read_text()
calls=0
for name in paths[2:]:
    proofs[name]=counts(name+".verify.log",verify)
    module=Path(name).read_text()
    for fn,params,requires in re.findall(
            r"^pub fn (\w+)\((.*)\) -> .*\n(  requires )?",module,re.M):
        if requires or re.search(r"\b(?:Arena|Pool|FixedArray|FixedRows)\[",params):
            calls+=len(re.findall(r"\b"+fn+r"\(",root))
assert (approved,sites)==tuple(map(sum,zip(*proofs.values()))),proofs
assert total==sites+calls,(total,sites,calls)
def remaining(log):
    return re.findall(r"\[LEAN_\w+\] (\w+) .*?site #\d+ \[(\w+)\]",Path(log).read_text())
local=Counter(remaining("joined.verify.log"))
linked=Counter(remaining("graph.verify.log"))
for name in paths[2:]:
    linked.update(remaining(name+".verify.log"))
assert sum(local.values())==left and sum(linked.values())==residual
assert not linked-local,linked-local
assert all(kind=="call_requires" for fn,kind in local-linked),local-linked
uncertified=sum((local-linked).values())
assert left==residual+uncertified and flat==approved+calls-uncertified
print("Lean module totals",proofs,"standalone call preconditions",calls,"residual",uncertified)
result=dict(modules=proofs,standalone_calls=calls,standalone_residual=uncertified,approved=approved,sites=sites,residual=residual,imports=header[len(prefix):].split(", "),
            sha256={p:sha256(Path(p).read_bytes()).hexdigest() for p in paths},
            commands=[*(f"laser verify {p} --lean --target=native64" for p in proofs),
                      "laser build graph.lsrk --release --lean --target=native64 --emit-abi graph_abi --static-lib libgraph.a",
                      "laser build graph.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_p_tree_view --wasm-export laser_cs_p_span_map --wasm-export laser_cs_p_store_extent --wasm-export laser_cs_p_extent_close --wasm-export laser_cs_p_file_request --wasm-export laser_cs_p_session_open --wasm-export laser_cs_p_session_finish --wasm-export laser_cs_p_boot --wasm-export laser_cs_p_retired_id --wasm-export laser_cs_p_apply_optional --wasm-export laser_cs_p_margin_map --wasm-export laser_cs_known_unit_static --wasm-export laser_cs_scan_raw --wasm-export laser_cs_lex --wasm-export laser_cs_p_action_line --wasm-export laser_cs_p_action --wasm-export laser_cs_scope_literal_roles --wasm-export laser_cs_rescope --wasm-export laser_cs_implicit_notfound --wasm-export laser_cs_implicit_notfound_view --wasm-export laser_cs_resolve_clock_timelines --wasm-export laser_cs_summary --wasm-export laser_cs_scope_collect"])
Path("graph.json").write_text(json.dumps(result,indent=2)+"\n")
