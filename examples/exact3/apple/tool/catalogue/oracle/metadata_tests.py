"""Compare metadata lookup and syntax diagnostics to the pinned host reader."""
from pathlib import Path
import json,os,re,shutil,subprocess
from recipe_tests import literal

vectors=Path(__file__).resolve().parent/"metadata_vectors.jsonl"


def inputs():
    for value in ["","a/../b","/tmp/🍏",'"quote"',"\n\t","a\0b","\\",None,1,{},[],True]:
        yield json.dumps({"target_directory":value})
    yield '{"target_directory":"first","target_directory":"last"}'
    yield '{"target_\\u0064irectory":"escape"}'
    yield '{"other":{"target_directory":"wrong"}}'
    yield '{"target_directory":true,"target_directory":""}'
    yield '  {"target_directory" : "a"}\r\n'
    for text in ["{}","null","3","[]","[{}]",'""',"false",""," ","[","{","{\"","[1","{\"x\":1","{\"x\" 3}",
                 "[1 2]","{\"a\":1 2}","nux","?","\"\\x\"","00","1e999","\"\\uxx00\"","\"\n\"","{1:3}",
                 "\"\\udc00\"","[0,]","4 3","\"\\ud800\"","["*129+"]"*129," \n{\n\"key\":\n\n","{\"é\":12,}"]:
        yield text


def harvest(work,tree):
    original=(Path(os.environ["RUST_TREE"])/"apple/tool/src/build/catalogue.rs").read_text()
    a=original.index("    let metadata: serde_json::Value")
    b=original.index("    host_commands(&root(), target)",a)
    body=original[a:b].replace('&run("cargo", &metadata)?',"data")
    assert "serde_json::from_str(data)" in body
    source='''use std::io::Read;
fn get(data:&str)->Result<String,String>{
'''+body+'''    Ok(target.to_owned())
}
fn main(){
    let mut data=String::new();
    std::io::stdin().read_to_string(&mut data).unwrap();
    match get(&data){Ok(v)=>print!("2{v}"),Err(v) if v=="Cargo named no target directory"=>print!("1"),Err(v)=>print!("3{v}")}
}
'''
    (work/"metadata_reference.rs").write_text(source)
    env=dict(os.environ,CARGO_TARGET_DIR=str(work/"cargo"))
    subprocess.run(["cargo","build","--jobs","1","--locked","--offline","-p","serde_json"],env=env,cwd=tree,check=True)
    lib=work/"cargo/debug"
    search=[arg for d in sorted({p.parent for p in lib.rglob("*.rlib")}) for arg in ("-L","dependency="+str(d))]
    subprocess.run(["rustc","--edition=2021","metadata_reference.rs",*search,
                    "--extern","serde_json="+str(lib/"libserde_json.rlib"),"-o","metadata_reference"],cwd=work,check=True)
    rows=[]
    for text in inputs():
        reply=subprocess.check_output([work/"metadata_reference"],input=text.encode(),cwd=work).decode()
        rows.append(json.dumps([text,int(reply[0]),reply[1:]]))
    return "".join(row+"\n" for row in rows)


def cases():
    for i,line in enumerate(vectors.read_text().splitlines()):
        text,kind,value=json.loads(line)
        check="length[0]==77" if kind==1 else f"length[0]=={len(value.encode())} and dst.as_slice().eq_at(0,{literal(value.encode())})"
        yield f'''pub fn test_at_metadata_{i}() -> bool:
	facets fuel
	var tape: FixedArray[u32,320]=fixed_new()
	var canonical: FixedArray[u8,320]=fixed_new()
	var dst: FixedArray[u8,180]=fixed_new()
	var length: FixedArray[u32,1]=fixed_new()
	length[0]=77
	let data={literal(text.encode())}
	if at_host_metadata(data:, edit tape: tape.as_mut_slice(), edit canonical: canonical.as_mut_slice(), edit dst: dst.as_mut_slice(), edit length: length.as_mut_slice())!={kind}: return false
	return {check}
'''
    yield r'''pub fn test_at_metadata_refusal() -> bool:
	facets fuel
	var tape: FixedArray[u32,48]=fixed_new()
	var canonical: FixedArray[u8,48]=fixed_new()
	var dst: FixedArray[u8,8]=fixed_new()
	var length: FixedArray[u32,1]=fixed_new()
	let data=b"{\"target_directory\":\"hello\"}"
	if at_host_metadata(data:, edit tape: tape.as_mut_slice(), edit canonical: canonical.as_mut_slice(), edit dst: dst.as_mut_slice(), edit length: length.as_mut_slice().take_mut(0))!=0: return false
	if at_host_metadata(data:, edit tape: tape.as_mut_slice().take_mut(1), edit canonical: canonical.as_mut_slice(), edit dst: dst.as_mut_slice(), edit length: length.as_mut_slice())!=4: return false
	if at_host_metadata(data:, edit tape: tape.as_mut_slice(), edit canonical: canonical.as_mut_slice().take_mut(1), edit dst: dst.as_mut_slice(), edit length: length.as_mut_slice())!=4: return false
	if at_host_metadata(data:, edit tape: tape.as_mut_slice(), edit canonical: canonical.as_mut_slice(), edit dst: dst.as_mut_slice().take_mut(4), edit length: length.as_mut_slice())!=4: return false
	return at_host_metadata(data: b"bad", edit tape: tape.as_mut_slice(), edit canonical: canonical.as_mut_slice(), edit dst: dst.as_mut_slice(), edit length: length.as_mut_slice())==4
'''


def stage(folder):
    from projections import selected
    root=Path.cwd().parent
    folder.mkdir(exist_ok=True,parents=True)
    for name in ("radix","pull","text","number","fields","json"):
        p=root/"vendor/base"/(name+".lsrk")
        shutil.copyfile(p,folder/p.name)
    vendor=root/"vendor/web-bake"
    parts=[selected((root/"shared/cargo_messages.lsrk").read_text(),"at_cargo_field"),
           (vendor/"bytes.lsrk").read_text(),selected((vendor/"errors.lsrk").read_text(),"wb_decimal"),
           (vendor/"json_error.lsrk").read_text(),Path("metadata.lsrk").read_text()]
    body=re.sub(r'^from .*\n|^@export_abi\n|^pub ', '', "\n".join(parts),flags=re.M)
    head='''from "pull.lsrk" import base_pull
from "json.lsrk" import base_json, base_unquote
'''
    tests=list(cases())
    (folder/"metadata_test.lsrk").write_text(head+body+"\n"+"\n".join(tests))
    return len(tests)


def replay(folder,env,wasm):
    import native_report
    n=stage(folder)
    native_report.run(folder,env,"metadata_test.lsrk",n)
    print("Host metadata on all three arms",n,flush=True)
    if wasm:
        s=(folder/"metadata_test.lsrk").read_text()
        (folder/"metadata_wasm.lsrk").write_text(s.replace("pub fn test_","@export_abi\npub fn test_"))
        subprocess.run([env["LASER"],"build","metadata_wasm.lsrk","--release","--lean","--target=wasm32","-o","metadata.wasm"],cwd=folder,env=env,check=True)
        subprocess.run(["node",Path.cwd().parent/"oracle/wasm.js",folder/"metadata.wasm",str(n)],env=env,check=True)
    return n
