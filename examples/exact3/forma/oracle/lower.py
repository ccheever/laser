"""Opt-in downstream test. Run when contract/lower is present alongside Forma."""
import hashlib
import json
import check as c
import handoff
import shared
from vendor import stage
from pathlib import Path

c.work=c.target_dir/"forma-lower"
c.stage=c.report["rung2"]
dst=c.work/"cross"
stage(dst)
lower=Path('../contract/lower')
sources={}
for path, file in [('shared/design.lsrk','cl_design.lsrk'), ('params/tokens.lsrk','params.lsrk'),('types.lsrk','types.lsrk')]:
    data=(lower/path).read_text()
    if file=="params.lsrk":
        # This standalone operation is the only params import in cl_design.
        # Keep its implementation verbatim without unrelated dependencies.
        data=data[data.index('pub fn cl_motion_tokens_and_var_tokens'):].split('\n\n',1)[0]+'\n'
    sources[path]=hashlib.sha256(data.encode()).hexdigest()
    c.write(dst/file,data)
src,_=handoff.program(direct=True)
src='''from "types.lsrk" import ClNoted
from "cl_design.lsrk" import ClDesignState, cl_design_note, cl_design_prepare, cl_design_probe, cl_design_motion
'''+src
src=src.replace('\treturn folds.len==2', '''	var state=cl_design_note(generation: 9,design: 7,packages: 35,theme: 0xffffffff)
	if not cl_design_prepare(edit state:,generation: 9,designs:,parsed: 0,merged: 0,has_params: true): return false
	let selected=designs.at(1)
	let repeat=cl_design_probe(state:,generation: 9,edit designs:,params: selected.params,tokens: selected.tokens)
	if repeat!=3: return false
	let test=designs.at(repeat)
	if test.axes!=designs.at(0).axes or test.icons!=designs.at(0).icons: return false
	if table.as_slice().read_u32_le(test.params+16)!=10: return false
	if not cl_design_motion(edit state:,generation: 9,folds:,result: 1): return false
	if state.fold!=1: return false
	return folds.len==2''')
caller=dst/"test_lower.lsrk"
c.write(caller,src)
data=dict(compiler_pin=c.compiler_pin(),lower=sources,caller=hashlib.sha256(src.encode()).hexdigest(),**shared.probe(caller))
assert data["compiler_pin"]==c.report["compiler_pin"]==c.compiler_pin()
c.write(Path("shared/oracle/lower.json"),json.dumps(data,indent=2)+"\n")
print(data,flush=True)
