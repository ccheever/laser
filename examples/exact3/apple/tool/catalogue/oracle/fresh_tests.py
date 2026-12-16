"""Emit archive freshness results from the pinned Cargo message iterator."""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
from recipe_tests import literal

vectors=Path(__file__).resolve().parent/"fresh_vectors.jsonl"


def examples():
    def artifact(files, fresh=True, kind="compiler-artifact"):
        return json.dumps(dict(reason=kind,filenames=files,fresh=fresh),separators=(",",":"))
    raw=b"target/a.a"
    name=raw.decode()
    yes=artifact([name])
    no=artifact([name],False)
    for output in ["","garbage","null","{}",yes,no,"42\r\n"+yes,yes+"\n"+no,no+"\n"+yes,
                   artifact([name],None)+"\n"+yes, artifact([name],0),artifact([name],"false"),
                   artifact([name],{}),artifact([name],[]),artifact([name],True,"build-script-executed"),
                   artifact([name],True,"x")+"\n"+no,artifact([name],False,"compiler-artifact0"),
                   '{"reason":"compiler-artifact"}', '{"reason":"compiler-artifact","filenames":["target/a.a"]}',
                   '{"reason":"compiler-artifact","filenames":["target/a.a"],"fresh":false,"fresh":true}',
                   '{"reason":"compiler-artifact","fresh":true,"filenames":null}',yes[:-1],yes+yes]:
        yield raw,output
    for files in [None,name,{},[None],[{}],[],[1,name],[{"file":name}],[[name]],[[],[name],name],
                  ["target","a.a"],["a.a"],["target/a.a/child"],["target/a.aX"],["x",name,"b"],
                  ["target//./a.a/"],["target/../target/a.a"],["./target/a.a"],["target/a.a/."],
                  ["x","y",name,"tail"],[{"tag":name},None,True,name]]:
        yield raw,artifact(files,False)
    for path,value in [(b"",""),(b".",""),(b"./","."),(b"/","//"),(b"//x","/x/."),
                       (b"/x","x"),(b"../a","../a"),(b"x/\xff","x/�"),(b"xx\0","xx\0"),
                       ("猫/a".encode(),"猫/./a"),(b"x\ny","x\ny"),(b"\"","\""),(b"\\","\\")]:
        yield path,artifact([value])
    yield raw,artifact(["x"],False)+"\n"+yes
    yield raw,"[]\n"+artifact([name],[])+"\n"+no


def harvest(work,tree):
    rust=(Path(os.environ["RUST_TREE"])/"apple/tool/src/build/catalogue.rs").read_text()
    def extract(sig):
        start=rust.index(sig)
        return rust[start:rust.index("\n}",start)+2]+"\n"
    code="""use std::{path::Path,os::unix::ffi::OsStrExt};
mod original {
use super::*;
"""+extract("pub(super) fn cargo_messages(")+extract("fn archive_fresh(")+r'''
pub(super) fn answer(archive:&Path,output:&str)->u32 {
    match archive_fresh(archive,output) {None=>0,Some(false)=>1,Some(true)=>2}
}
}
fn main(){
    use std::io::Read;
    let mut raw=Vec::new();
    std::io::stdin().read_to_end(&mut raw).unwrap();
    let n=u32::from_le_bytes(raw[..4].try_into().unwrap()) as usize;
    let archive=Path::new(std::ffi::OsStr::from_bytes(&raw[4..4+n]));
    let output=std::str::from_utf8(&raw[4+n..]).unwrap();
    println!("{}",original::answer(archive,output));
}
'''
    (work/"fresh_reference.rs").write_text(code)
    env=dict(os.environ,CARGO_TARGET_DIR=str(work/"cargo"))
    subprocess.run(["cargo","build","--jobs","1","--locked","--offline","-p","serde_json"],
                   env=env,cwd=tree,check=True)
    lib=work/"cargo/debug"
    locations=sorted({p.parent for p in lib.rglob("*.rlib")})
    search=[arg for d in locations for arg in ("-L","dependency="+str(d))]
    subprocess.run(["rustc","--edition=2021","fresh_reference.rs",*search,
                    "--extern","serde_json="+str(lib/"libserde_json.rlib"),"-o","fresh_reference"],cwd=work,check=True)
    rows=[]
    for raw,output in examples():
        data=len(raw).to_bytes(4,"little")+raw+output.encode()
        n=int(subprocess.check_output([work/"fresh_reference"],cwd=work,input=data))
        rows.append(json.dumps([raw.hex(),output,n]))
    return "".join(row+"\n" for row in rows)


def cases():
    for i,line in enumerate(vectors.read_text().splitlines()):
        raw,output,want=json.loads(line)
        yield f"""pub fn test_at_fresh_{i}() -> bool:
	facets fuel
	return expect_fresh(archive: {literal(bytes.fromhex(raw))}, output: {literal(output.encode())}, n: {want})
"""
    yield r'''pub fn test_at_fresh_short() -> bool:
	facets fuel
	let output=b"{\"reason\":\"compiler-artifact\",\"filenames\":[\"abcd\"],\"fresh\":true}"
	var tape: FixedArray[u32,96]=fixed_new()
	var body: FixedArray[u8,96]=fixed_new()
	var name: FixedArray[u8,4]=fixed_new()
	if at_catalogue_fresh(archive: b"abcd", output:, edit tape: tape.as_mut_slice().take_mut(0), edit canonical: body.as_mut_slice(), edit name: name.as_mut_slice())!=3: return false
	if at_catalogue_fresh(archive: b"abcd", output:, edit tape: tape.as_mut_slice(), edit canonical: body.as_mut_slice().take_mut(0), edit name: name.as_mut_slice())!=3: return false
	for i in 0..<4:
		if at_catalogue_fresh(archive: b"abcd", output:, edit tape: tape.as_mut_slice(), edit canonical: body.as_mut_slice(), edit name: name.as_mut_slice().take_mut(i))!=3: return false
	return at_catalogue_fresh(archive: b"abcd", output:, edit tape: tape.as_mut_slice(), edit canonical: body.as_mut_slice(), edit name: name.as_mut_slice())==2
'''


def stage(folder):
    from projections import selected
    root=Path.cwd().parent
    folder.mkdir(exist_ok=True,parents=True)
    shutil.copyfile(root/"types.lsrk",folder/"types.lsrk")
    for name in ("radix","pull","text","number","fields","json"):
        p=root/"vendor/base"/(name+".lsrk")
        shutil.copyfile(p,folder/p.name)
    parts=[selected((root/"catalogue_inputs/loader.lsrk").read_text(),"at_ci_part at_ci_path"),
           (root/"shared/cargo_messages.lsrk").read_text(),
           selected((root/"shared/audit_wire.lsrk").read_text(),"at_audit_kind"),Path("fresh.lsrk").read_text()]
    body=re.sub(r'^from .*\n|^@export_abi\n|^pub ', '', "\n".join(parts),flags=re.M)
    head='''from "types.lsrk" import AtSpan
from "pull.lsrk" import base_pull
from "json.lsrk" import base_json, base_unquote
'''
    helper='''fn expect_fresh(archive, output: Slice[u8], n: u32) -> bool:
	facets fuel
	var tape: FixedArray[u32,384]=fixed_new()
	var body: FixedArray[u8,384]=fixed_new()
	var name: FixedArray[u8,96]=fixed_new()
	return at_catalogue_fresh(archive:, output:, edit tape: tape.as_mut_slice(), edit canonical: body.as_mut_slice(), edit name: name.as_mut_slice())==n
'''
    tests=list(cases())
    (folder/"fresh_test.lsrk").write_text(head+body+"\n"+helper+"\n"+"\n".join(tests))
    return len(tests)


def replay(folder,env,wasm):
    import native_report
    n=stage(folder)
    native_report.run(folder,env,"fresh_test.lsrk",n)
    print("Archive freshness on all three arms",n,flush=True)
    if wasm:
        s=(folder/"fresh_test.lsrk").read_text()
        (folder/"fresh_wasm.lsrk").write_text(s.replace("pub fn test_","@export_abi\npub fn test_"))
        subprocess.run([env["LASER"],"build","fresh_wasm.lsrk","--release","--lean","--target=wasm32","-o","fresh.wasm"],cwd=folder,env=env,check=True)
        subprocess.run(["node",Path.cwd().parent/"oracle/wasm.js",folder/"fresh.wasm",str(n)],env=env,check=True)
    return n
