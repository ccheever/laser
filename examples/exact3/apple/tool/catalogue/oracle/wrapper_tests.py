"""Record publication requests and resulting errors on a private filesystem."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
from recipe_tests import literal

vectors=Path(__file__).resolve().parent/"wrapper_vectors.jsonl"


def harvest(work,tree):
    build=Path(os.environ["RUST_TREE"])/"apple/tool/src/build"
    rust=(build/"catalogue.rs").read_text()
    start=rust.index("pub(super) struct DeviceWrapper {")
    source=rust[start:rust.index("fn archive_fresh(",start)]
    assert source.count("snapshot.try_exists()?")==1
    source=source.replace("snapshot.try_exists()?","probe_exists(&snapshot)?")
    start=rust.index("fn cargo_options_end(")
    source+=rust[start:rust.index("\n}",start)+2]+"\n"
    source+=(build/"catalogue_recipe.rs").read_text().splitlines()[1]+"\n"
    source+=r'''
use std::process::Command;
fn strings(args:&[&str])->Vec<String>{args.iter().map(|s|s.to_string()).collect()}
pub(super) fn bad_config()->String {
    use std::os::unix::ffi::OsStrExt;
    let value=DeviceWrapper{path:Path::new(std::ffi::OsStr::from_bytes(b"x\xff")).into(),digest:String::new()};
    value.configure(&mut Command::new("cargo"),&mut Vec::new()).unwrap_err().to_string()
}
'''
    (work/"wrapper_original.rs").write_text(source)
    shutil.copyfile(Path(__file__).with_name("wrapper_reference.rs"),work/"wrapper_reference.rs")
    env=dict(os.environ,CARGO_TARGET_DIR=str(work/"cargo"))
    subprocess.run(["cargo","build","--jobs","1","--locked","--offline","-p","sha2@0.10.9","-p","toml"],
                   cwd=tree,env=env,check=True)
    lib=work/"cargo/debug"
    locations=sorted({p.parent for p in lib.rglob("*.rlib")})
    search=[arg for d in locations for arg in ("-L","dependency="+str(d))]
    subprocess.run(["rustc","--edition=2021","wrapper_reference.rs",*search,
                    "--extern","sha2="+str(lib/"libsha2.rlib"),"--extern","toml="+str(lib/"libtoml.rlib"),
                    "-o","wrapper_reference"],cwd=work,check=True)
    rows=[]
    for name in ["ok","body","quote","invalid","header","wrong","config","read","hit","extra-mode",
                 "file","mode","different","short","link"]+[f"fail{i}" for i in range(1,12)]:
        with tempfile.TemporaryDirectory(dir=work) as cwd:
            data=subprocess.check_output([work/"wrapper_reference",name],cwd=cwd,text=True)
        rows.append(json.dumps([name,data.splitlines()]))
    return "".join(row+"\n" for row in rows)


def check(code,call,data):
    n=len(data)
    code.extend([f"\tfor j in 0..<{n}:","\t\tbuf[j]=91",
                 f"\t\tif {call}.take_mut(j))!={n} or buf[j]!=91: return false",
                 f"\tif {call}.take_mut({n}))!={n} or not buf.as_slice().eq_at(0,{literal(data)}): return false"])


def cases():
    for i,line in enumerate(vectors.read_text().splitlines()):
        name,data=json.loads(line)
        code=[f"pub fn test_at_wrapper_{i}() -> bool:","\tfacets fuel","\tvar buf: FixedArray[u8,384]=fixed_new()"]
        expected=next((bytes.fromhex(s[6:]) for s in data if s.startswith("bytes ")),b"")
        if "ready" in data: data=data[data.index("ready")+1:]
        tag,detail=data[-1].split(" ",1)
        trace=[(int(k),v) for k,v in (s.split(" ",1) for s in data[:-1]) if k.isdigit()]
        snapshot=next((v for k,v in trace if k==3),"")
        digest=snapshot.split("remap-rustc-")[-1].encode()
        roles={2:1,3:4,4:2,5:2,6:3,7:3,8:3,9:2,10:4,11:4,16:5,18:4}
        seen=set()
        for k,v in trace:
            if k==1 or roles[k] in seen: continue
            role=roles[k]
            seen.add(role)
            base=b"root" if role==5 else b"cache/"
            check(code,f"at_catalogue_wrapper_path(role: {role}, base: {literal(base)}, digest: {literal(digest)}, edit dst: buf.as_mut_slice()",v.encode())
        operations=[k for k,v in trace if k<=11]
        if operations:
            assert operations[0]==1
            if "mode 365" not in data and 7 in operations: assert name=="fail7"
            actual=next((bytes.fromhex(s[6:]) for s in data if s.startswith("bytes ")),b"")
            file,mode=next((s.split()[1:] for s in data if s.startswith("meta ")),("false","0"))
            end=13 if tag=="ok" else 14 if name.startswith("fail") else 12
            if end==13: assert detail.encode()==digest
            if 9 in operations and end==14 and operations[-1]==9: operations[-1]=15
            for p,action in zip([0]+operations,operations+[end]):
                observed=0 if name==f"fail{p}" else 2 if p==3 and action==10 else 1
                code.append(f"\tif at_catalogue_wrapper_step(phase: {p}, observed: {observed}, file: {file}, mode: {mode}, actual: {literal(actual if p==11 else b'')}, expected: {literal(expected if p==11 else b'')})!={action}: return false")
        if tag=="error":
            issue={"read":1,"invalid":2,"wrong":3,"header":3,"config":6}.get(name,5)
            cause="injected I/O"
            if issue==5 and not name.startswith("fail"):
                cause=detail.removeprefix("snapshot toolchain/device/remap-rustc: ").removesuffix("; check the private target directory")
                check(code,f"at_catalogue_wrapper_error(issue: 4, detail: {literal(snapshot.encode())}, edit dst: buf.as_mut_slice()",cause.encode())
            check(code,f"at_catalogue_wrapper_error(issue: {issue}, detail: {literal(cause.encode())}, edit dst: buf.as_mut_slice()",detail.encode())
        code.append("\treturn true\n")
        yield "\n".join(code)
    yield '''pub fn test_at_wrapper_misuse() -> bool:
	facets fuel
	var buf: FixedArray[u8,96]=fixed_new()
	for p in 0..<19:
		if p==9 or p==15: continue
		for obs in 0..<4:
			if (p==0 and obs!=1) or p>11 or (obs>1 and (p!=3 or obs!=2)):
				if at_catalogue_wrapper_step(phase: p, observed: obs, file: false, mode: 0, actual: b"", expected: b"")!=0: return false
	for p in 7..<10:
		if at_catalogue_wrapper_path(role: p, base: b"", digest: b"", edit dst: buf.as_mut_slice())!=0: return false
		if at_catalogue_wrapper_error(issue: p, detail: b"", edit dst: buf.as_mut_slice())!=0: return false
	if at_catalogue_wrapper_path(role: 0, base: b"", digest: b"", edit dst: buf.as_mut_slice())!=0: return false
	if at_catalogue_wrapper_error(issue: 0, detail: b"", edit dst: buf.as_mut_slice())!=0: return false
	if at_catalogue_wrapper_path(role: 4, base: b"d", digest: b"key", edit dst: buf.as_mut_slice())!=17: return false
	if not buf.as_slice().eq_at(0,b"d/remap-rustc-key"): return false
	if at_catalogue_wrapper_path(role: 4, base: b"", digest: b"k", edit dst: buf.as_mut_slice())!=13: return false
	return buf.as_slice().eq_at(0,b"remap-rustc-k")
'''
