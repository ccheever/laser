"""Compare path construction and private publication handoff with Rust."""
import json,os,shutil,subprocess
from pathlib import Path
from recipe_tests import literal

vectors=Path(__file__).resolve().parent/"handover_vectors.jsonl"


def harvest(work):
    src=(Path(os.environ["RUST_TREE"])/"apple/tool/src/build/catalogue.rs").read_text()
    assert 'catalogue restored {hits}/{} archives' in src
    body=""
    for sig in ["fn fixture_directory(","fn reads(","pub(super) fn read(simulator:"]:
        i=src.index(sig)
        body+=src[i:src.index("\n}",i)+2]+"\n"
    body=body.replace("pub(super) ","").replace("std::process::id()","917")
    (work/"handover_original.rs").write_text(body)
    shutil.copyfile(Path(__file__).with_name("handover_reference.rs"),work/"handover_reference.rs")
    subprocess.run(["rustc","--edition=2021","handover_reference.rs","-o","handover_reference"],cwd=work,check=True)
    rows=[]
    binary=work/"handover_reference"
    for root in ["/w","r//",""]:
        for target in [None,b"",b"/t",b"./t",b"x///",b"\xff"]:
            for name in ["","fixture","/a","dir/name","猫"]:
                env=os.environ.copy()
                env.pop("CARGO_TARGET_DIR",None)
                if target is not None:env["CARGO_TARGET_DIR"]=os.fsdecode(target)
                raw=subprocess.check_output([binary,"path",root,name],cwd=work,env=env,text=True)
                rows.append(["path",root,None if target is None else target.hex(),name,raw])
    for a,b in [(0,0),(0,34),(18,34),(29,34),(50,50),(1,4294967295)]:
        text=subprocess.check_output([binary,"ratio",str(a),str(b)],cwd=work,text=True)
        rows.append(["ratio",str(a),str(b),text])
    for mode in ("absent","missing","private","error"):
        trace=subprocess.check_output([binary,"read",mode],cwd=work,text=True)
        rows.append(["read",mode,trace])
    return "".join(json.dumps(r)+"\n" for r in rows)


def cases():
    for i,line in enumerate(vectors.read_text().splitlines()):
        kind,*values=json.loads(line)
        code=[f"pub fn test_at_handover_{i}() -> bool:","\tfacets fuel"]
        if kind=="read":
            mode,trace=values
            phase=0
            for tag in trace:
                observed=2 if tag=="5" else 0 if tag=="4" else 1
                code.append(f"\tif at_catalogue_handoff(phase: {phase},observed: {observed})!={tag}: return false")
                phase=int(tag)
        if kind=="ratio":
            a,b,value=values
            code+=["\tvar dst: FixedArray[u8,32]=fixed_new()",
                f"\tif at_catalogue_display(role: 3,present: false,base: {literal(a.encode())},part: {literal(b.encode())},edit dst: dst.as_mut_slice())!={len(value)}: return false",
                f"\tif not dst.as_slice().eq_at(0,{literal(value.encode())}): return false"]
        if kind=="path":
            root,target,name,raw=values
            expected=bytes.fromhex(raw)
            code+=["\tvar first: FixedArray[u8,64]=fixed_new()","\tvar leaf: FixedArray[u8,64]=fixed_new()","\tvar dst: FixedArray[u8,64]=fixed_new()",
                f"\tlet a=at_catalogue_display(role: 1,present: {str(target is not None).lower()},base: {literal(root.encode())},part: {literal(bytes.fromhex(target or ''))},edit dst: first.as_mut_slice())",
                f'\tlet b=at_catalogue_display(role: 4,present: true,base: {literal(name.encode())},part: b"917",edit dst: leaf.as_mut_slice())',
                f"\tif at_catalogue_display(role: 2,present: true,base: first.as_slice().take(as_u32(a)),part: leaf.as_slice().take(as_u32(b)),edit dst: dst.as_mut_slice())!={len(expected)}: return false",
                f"\tif not dst.as_slice().eq_at(0,{literal(expected)}): return false"]
        yield "\n".join(code+["\treturn true\n"])
    yield '''pub fn test_at_handover_protocol() -> bool:
	facets fuel
	var dst: FixedArray[u8,1]=fixed_new()
	if at_catalogue_handoff(phase: 3,observed: 0)!=0: return false
	if at_catalogue_handoff(phase: 1,observed: 3)!=0: return false
	if at_catalogue_handoff(phase: 1,observed: 2)!=5: return false
	if at_catalogue_handoff(phase: 0,observed: 0)!=1: return false
	return at_catalogue_display(role: 0,present: true,base: b"",part: b"",edit dst: dst.as_mut_slice())==-1
'''
