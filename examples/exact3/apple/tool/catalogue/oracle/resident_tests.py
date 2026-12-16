"""Compare resident request order, lock decisions, paths and terminal errors."""
from pathlib import Path
import json
import os
import shutil
import subprocess
from recipe_tests import literal

vectors=Path(__file__).resolve().parent/"resident_vectors.jsonl"


def harvest(work):
    src=(Path(os.environ["RUST_TREE"])/"apple/tool/src/build/catalogue.rs").read_text()
    start=src.index("pub(super) fn compile_resident_with(")
    end=src.index("/// Watches",start)
    (work/"resident_original.rs").write_text(src[start:end])
    shutil.copyfile(Path(__file__).with_name("resident_reference.rs"),work/"resident_reference.rs")
    subprocess.run(["rustc","--edition=2021","--cfg","test","resident_reference.rs","-o","resident_reference"],cwd=work,check=True)
    rows=[]
    for name in ["cold","fresh","verified","empty","wait","home","missing-name"]+[
            f"fail{x}" for x in [1,2,4,5,6,7,8,9,10,11,12,33]]:
        data=subprocess.check_output([work/"resident_reference",name],cwd=work,text=True)
        rows.append(json.dumps([name,data.splitlines()]))
    return "".join(row+"\n" for row in rows)


def compare(code,call,data):
    n=len(data)
    code.extend([f"\tfor j in 0..<{n}:","\t\tbuf[j]=91",
                 f"\t\tif {call}.take_mut(j))!={n} or buf[j]!=91: return false",
                 f"\tif {call}.take_mut({n}))!={n} or not buf.as_slice().eq_at(0,{literal(data)}): return false"])


def cases():
    for i,line in enumerate(vectors.read_text().splitlines()):
        name,data=json.loads(line)
        code=[f"pub fn test_at_resident_trace_{i}() -> bool:","\tfacets fuel","\tvar buf: FixedArray[u8,192]=fixed_new()"]
        events=[line.split(" ",1) for line in data]
        phases=[int(k) for k,v in events if k.isdigit() and k!="33"]
        key=b"" if name=="empty" else "a/π".encode()
        directory=b"area/inputs-"+key
        failure=next((v for k,v in events if k=="error"),None)
        if name=="missing-name":
            phases.append(11)
            code.append('\tif at_catalogue_resident_path(role: 5, base: b"work", value: b"/", edit dst: buf.as_mut_slice())!= -1: return false')
        else:
            end={1:21,2:21,4:21,5:25,6:26,7:27,8:15,9:15,10:30,11:31,12:31}
            phases.append(end[phases[-1]] if failure and name!="fail33" else
                          14 if any(k=="ok" and v.endswith(" true") for k,v in events) else 13)
        for phase,action in zip([0]+phases,phases):
            observed=0 if name==f"fail{phase}" else 1
            if (phase,action) in [(2,3),(6,7),(10,12)]:observed=2
            code.append(f"\tif at_catalogue_resident(phase: {phase}, observed: {observed})!={action}: return false")
        if failure and phases[-1]!=15:
            issue={"fail33":33,"missing-name":32}.get(name,phases[-1])
            compare(code,f'at_catalogue_resident_text(issue: {issue}, detail: b"not available", edit dst: buf.as_mut_slice()',failure.encode())
        for k,v in events:
            if k=="env" and v.startswith("CARGO_LOG "):
                compare(code,'at_catalogue_resident_text(issue: 1, detail: b"", edit dst: buf.as_mut_slice()',v.split(" ",1)[1].encode())
            roles={"1":1,"7":2,"6":3,"5":4,"11":5,"12":5}
            if k not in roles:continue
            role=roles[k]
            base={3:directory,5:b"work"}.get(role,b"area/")
            value=b"build//lib.a/." if role==5 else key
            call=f"at_catalogue_resident_path(role: {role}, base: {literal(base)}, value: {literal(value)}, edit dst: buf.as_mut_slice()"
            compare(code,call,v.encode())
        code.append("\treturn true\n")
        yield "\n".join(code)
    yield '''pub fn test_at_resident_controls() -> bool:
	facets fuel
	var buf: FixedArray[u8,80]=fixed_new()
	for phase in 0..<35:
		for obs in 0..<4:
			if phase>12 or obs>2 or (phase==0 and obs!=1) or (phase==3 and obs==0) or (obs==2 and phase!=2 and phase!=6 and phase!=10):
				if at_catalogue_resident(phase:, observed: obs)!=0: return false
		if phase==0 or phase>5:
			if at_catalogue_resident_path(role: phase, base: b"x", value: b"x", edit dst: buf.as_mut_slice())!=0: return false
		if phase!=1 and phase!=3 and phase!=21 and phase!=25 and phase!=26 and phase!=27 and phase!=30 and phase!=31 and phase!=32 and phase!=33:
			if at_catalogue_resident_text(issue: phase, detail: b"", edit dst: buf.as_mut_slice())!=0: return false
	let line=b"resident inputs abc are held by another build. Waiting."
	let n=at_catalogue_resident_text(issue: 3, detail: b"abc", edit dst: buf.as_mut_slice())
	return n==as_i64(line.len) and buf.as_slice().eq_at(0,line)
'''
