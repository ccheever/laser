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
# Also check the actual IDs returned by lower, including a refused
# override. Lower shares the first design's immutable axes and icons.
def recheck(i, design):
    call=src.split(f"let h{i}=",1)[1].splitlines()[0]
    assert call.startswith(f"forma_check_probe(designs:,design: {i},")
    return call.replace(f"design: {i},",f"design: {design},")


final=src.split("\treturn folds.len==2",1)[1].splitlines()[0]
assert final.endswith("f.count==3")
src=src.replace("\treturn folds.len==2"+final, f"""\tif not (folds.len==2{final}): return false
\tlet h3={recheck(1,'repeat')}
\tif h3==0 or h3==0xffffffff or folds.len!=3 or folds.at(2).tokens!=h3: return false
\tlet rejected=designs.at(2)
\tlet missing=cl_design_probe(state:,generation: 9,edit designs:,params: rejected.params,tokens: rejected.tokens)
\tif missing!=4: return false
\tlet h4={recheck(2,'missing')}
\tif h4==0 or h4==0xffffffff or folds.len!=3 or f.count!=5: return false
\tlet published=store.as_slice().take(f.end)
\tif forma_folds_probe(book: f,data: published,design: repeat,probe: probe1)!=h3: return false
\tif forma_folds_probe(book: f,data: published,design: missing,probe: probe2)!=h4: return false
\tlet gap=forma_folds_find(data: published,h: h3,name: b"param.lib.Card.gap",tuple: 0,icon: false)
\tif gap==0 or published.read_u64_le(gap+16)!=0x4020000000000000: return false
\tlet bad=forma_folds_error(data: published,h: h4,i: 0)
\tlet prior=forma_folds_error(data: published,h: h2,i: 0)
\tif bad==0 or prior==0 or published.read_u32_le(h4+16)!=1: return false
\treturn published.tail(bad+4).eq_at(0,published.tail(prior+4).take(h3-prior-4))""")
# End the first result read loan before appending lower's next results.
i=src.index("\tlet data=store.as_slice()")
j=src.index("\tvar state=cl_design_note")
src=src[:i]+"\tif f.count==3:\n"+"".join("\t"+line for line in src[i:j].splitlines(True))+"\telse: return false\n"+src[j:]
caller=dst/"test_lower.lsrk"
c.write(caller,src)
data=dict(compiler_pin=c.compiler_pin(),lower=sources,caller=hashlib.sha256(src.encode()).hexdigest(),**shared.probe(caller))
assert data["compiler_pin"]==c.report["compiler_pin"]==c.compiler_pin()
c.write(Path("shared/oracle/lower.json"),json.dumps(data,indent=2)+"\n")
print(data,flush=True)
