"""Drive the shared mesh path with the geometry and source Rust recordings."""
import sys
import json
import hashlib
from pathlib import Path
from collections import Counter

sys.path.insert(0,"oracle")
from check import build, root, run, laser, wasm_linker, evidence
from laser_tests import complete
from exchange import joined
from overlay import replace

def checks():
    source=Path("geometry/oracle/replay.lsrk").read_text()
    source=replace(source,"let best=p3_sweep_pick(", """var winner=p3_region_begin()
		for slot in 0..<scan.count:
			let accepted=p3_region_offer(edit best: winner, index: slot, gap: ranks[2*slot], present: true, time: ranks[2*slot+1])
		let best=p3_mesh_pick(""")
    source=replace(source,"ranks: ranks.as_slice(), edit poly:", "winner:, edit poly:")
    source=replace(source,"let row=p3_patch_capture(p:, a: 11, b: 4294967307, ai: 3, bi: 7)",
                   "let row=p3_mesh_snapshot(p:, ai: 3, bi: 7)")
    source=replace(source,"row.a!=11 or row.b!=4294967307", "row.a!=0 or row.b!=1")
    i=source.index("fn p3_gt_shadow(")
    source=source[:i]+replace(source[i:],"let a=p3_gt_frame(d:, i: 1)","let frame=p3_gt_frame(d:, i: 1)")
    source=replace(source,"let status=p3_gt_covered(", """let a=p3_mt_loan(frame:, s: sa.as_slice())
	let status=p3_gt_covered(""")
    return source+"\n"+Path("terrain/oracle/replay.lsrk").read_text()+"\n"+Path("mesh/oracle/exchange/storage.lsrk").read_text()

def parity():
    from transport import joined
    wasm_linker()
    probe=checks()
    code=joined(probe)+"\n"+probe
    tests=[code]
    (build/"contacts.lsrk").write_text(code)
    run(laser,"build","contacts.lsrk","--release","--lean","--target=wasm32","-o","contacts.wasm")
    counts=Counter()
    for group,include in [("geometry",{"mesh_contact","sweep","shadow"}),("terrain",{"contact"})]:
        data=Path(group+"/oracle/vectors.txt").read_text().splitlines()
        rows=[r for r in data if r.split()[0] in include]
        entry="p3_probe_"+group
        target=group+"-mesh.txt"
        (build/target).write_text("\n".join(rows)+"\n")
        assert int(run("node",root/"oracle/group.mjs","contacts.wasm",target,entry))==len(rows)
        for i,line in enumerate(rows):
            category,data=line.split()
            counts[category]+=1
            text="".join(f"\\x{v:02x}" for v in bytes.fromhex(data))
            tests.append(f'pub fn test_p3_mesh_{category}_{i}() -> bool:\n\tfacets fuel\n\treturn {entry}(b"{text}")==0')
    print("Contact and region Wasm",counts,flush=True)
    (build/"contacts_cases.lsrk").write_text("\n".join(tests))
    result=complete(json.loads(run(laser,"test","contacts_cases.lsrk","--native-timeout-ms","3600000","--json")),"contacts_cases.lsrk")
    assert result["passed"]==sum(counts.values())+3
    evidence["contacts"]=dict(vectors=counts,tests=result["passed"],sha256=hashlib.sha256(code.encode()).hexdigest())
    print("Contact and exchange tests",result["passed"],flush=True)

if __name__=="__main__":
    parity()
    (build/"contacts.json").write_text(json.dumps(evidence,indent=2)+"\n")
