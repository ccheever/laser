"""Trace compiler input requests and final path order with the pinned audit."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
from recipe_tests import literal

vectors=Path(__file__).resolve().parent/"plan_vectors.jsonl"


def examples():
    def artifact(**fields):
        return dict(dict(reason="compiler-artifact",package_id="x",manifest_path="/w/p/Cargo.toml",
                    target={"src_path":"/w/p/src.rs"},filenames=["build/deps/libx.a"]),**fields)
    def script(**fields):
        return dict(dict(reason="build-script-executed",package_id="x",out_dir="build/x/out"),**fields)
    def case(*messages,dep="x: p/src.rs",extra=None):
        output="\r\n".join(m if isinstance(m,str) else json.dumps(m,separators=(",",":")) for m in messages)
        return output,dict({"build/deps/x.d":dep},**(extra or {}))
    a=artifact()
    for m in ["", "x\n42\n{}\n[]", script(), {"reason":"compiler-artifact2"}]:
        yield case(m)
    for key in ["package_id","manifest_path","target","filenames"]:
        yield case({k:v for k,v in a.items() if k!=key})
        yield case(artifact(**{key:None}))
    for m in [artifact(manifest_path="/"),artifact(target={}),artifact(target={"src_path":3}),
              artifact(filenames=[]),artifact(filenames=[[]]),artifact(filenames=["/"]),
              artifact(filenames=["build/build-script-build"]),artifact(filenames=["build/deps/libx.a",1])]:
        yield case(m)
    for value in ["","x:","x: ","x:  ","x: other","x: src.rs","x: p/src.rs","x: /w/p/src.rs",
                  "x: p/./src.rs p/src.rs a b a /root","x: p/src.rs foo\\ bar x\\ y\nx: other",
                  "x: /w/a /w/a/b /w/a.b /w//a/./b /w/a- /w/b","x: /x a\u0000 z\u0001 a\u0001 a"]:
        yield case(a,dep=value)
    yield case(artifact(filenames=["build/deps/libx.a",False]),dep="x: unknown")
    yield case(artifact(filenames=["build/deps/libx.a","build//deps/libx.a"]),a)
    yield case(artifact(filenames=["build/deps/libx.a","build/deps/liby.a"]),extra={"build/deps/y.d":"y: src.rs a b"})
    yield case(a,script(package_id="other",out_dir=None))
    yield case(a,script(package_id=1))
    yield case(a,script(out_dir=[]))
    for value in ["","cargo:rerun-if-changed=one\ncargo::rerun-if-changed=two\r\n",
                  "cargo::rerun-if-env-changed=UNKNOWN\n","cargo:rerun-if-env-changed=ICU4X_DATA_DIR",
                  "cargo:rerun-if-changed=/a\ncargo:rerun-if-changed=\n","cargo:rerun-if-changed=same\n"*2]:
        for key in ["build/x/output","build/x/run/stdout"]:
            yield case(script(),"?",a,script(),extra={key:value})
    yield case(a,artifact(manifest_path="/second/Cargo.toml"),script(),
               extra={"build/x/output":"cargo:rerun-if-changed=moved"})
    yield case('{"reason":"noise","reason":"compiler-artifact","package_id":"x","manifest_path":"m","target":{"src_path":"src.rs"},"filenames":["build/deps/libx.a"]}',dep="x: src.rs")
    yield case(artifact(package_id='a"b',manifest_path='dir/文.toml',target={'src_path':'dir/猫.rs'}),
               script(package_id='a"b'),dep="x: 猫.rs",extra={"build/x/output":"cargo:rerun-if-changed=🙃"})


def harvest(work,tree):
    build=Path(os.environ["RUST_TREE"])/"apple/tool/src/build"
    def extract(name,sig):
        text=(build/name).read_text()
        start=text.index(sig)
        return text[start:text.index("\n}",start)+2].replace("pub(super) fn","fn",1)+"\n"
    # Observe return values of the three host operations. Preserve
    # original evaluation order, branches, duplicate tests and errors.
    original=(build/"catalogue_audit.rs").read_text()
    original=original.replace("if run_stdout.is_file() {","if trace_file(&run_stdout) {")
    original=original.replace("let data = read_record(&record, build)?;",
                              "let data = read_record(&record, build)?; trace(1,&record,&data);")
    original=original.replace("check_path(&path, build, &covers)?;",
                              'trace(0,&path,""); check_path(&path, build, &covers)?;')
    prefix=r'''
use std::{collections::{BTreeSet,BTreeMap},path::{Path,PathBuf},fs};
type Result<T> = std::result::Result<T,Box<dyn std::error::Error>>;
fn trace(code:u32,p:&Path,s:&str) {println!("{}",serde_json::json!([code,p.to_str().unwrap(),s]));}
fn trace_file(p:&Path)->bool {
    let yes=p.is_file();
    trace(2,p,if yes {"x"} else {""});
    yes
}
'''
    end=r'''
}
fn main(){
    let input=std::env::args().nth(1).unwrap();
    let build=fs::canonicalize("build").unwrap();
    let answer=audit::check_compiler_inputs(&input,Path::new("/w"),&build,|_|true);
    println!("{}",serde_json::json!(answer.err().map(|e|e.to_string())));
}
'''
    code=prefix+extract("catalogue.rs","pub(super) fn cargo_messages(")+extract(
        "catalogue_recipe.rs","pub(super) fn declared_build_environment(")+"mod audit {\n"+original+end
    (work/"plan_reference.rs").write_text(code)
    env=dict(os.environ,CARGO_TARGET_DIR=str(work/"cargo"))
    subprocess.run(["cargo","build","--jobs","1","--locked","--offline","-p","serde_json"],
                   env=env,cwd=tree,check=True)
    lib=work/"cargo/debug"
    locations=sorted({p.parent for p in lib.rglob("*.rlib")})
    search=[arg for d in locations for arg in ("-L","dependency="+str(d))]
    subprocess.run(["rustc","--edition=2021","plan_reference.rs",*search,
                    "--extern","serde_json="+str(lib/"libserde_json.rlib"),"-o","plan_reference"],cwd=work,check=True)
    rows=[]
    for output,files in examples():
        with tempfile.TemporaryDirectory(dir=work) as tmp:
            for f,s in files.items():
                file=Path(tmp)/f
                file.parent.mkdir(exist_ok=True,parents=True)
                file.write_text(s)
            lines=subprocess.check_output([work/"plan_reference",output],cwd=tmp,text=True).splitlines()
            events=[json.loads(line) for line in lines]
            error=events.pop()
            assert not error or "missing or outside" not in error,(output,error)
            rows.append(json.dumps([output,events,error],ensure_ascii=True))
    return "".join(line+"\n" for line in rows)


def cases():
    for index,line in enumerate(vectors.read_text().splitlines()):
        output,events,error=json.loads(line)
        answers=b""
        cuts=[0]
        paths=[]
        reads=0
        checks=[f"pub fn test_at_audit_plan_{index}() -> bool:", "\tfacets fuel",
                "\tlet output="+literal(output.encode()),
                "\tvar cuts: FixedArray[u32, "+str(len(events)+1)+"]=fixed_new()"]
        def call(code,want,ends):
            checks.append(f"\tif not audit_expect(output:, data: {literal(answers)}, cuts: cuts.as_slice().take({len(cuts)}), code: {code}, want: {literal(want)}, reads: {reads}, ends: {literal(ends)}): return false")
        for code,path,answer in events:
            if not code:
                paths.append(path.encode())
                continue
            call(code,path.encode(),b"")
            reads+=int(code==1)
            answers+=answer.encode()
            cuts.append(len(answers))
            checks.append(f"\tcuts[{len(cuts)-1}]={len(answers)}")
        if error:
            call(3,error.encode(),b"")
        else:
            ends=bytes(sum(len(x) for x in paths[:i+1]) for i in range(len(paths)))
            call(0,b"".join(paths),ends)
        checks.append("\treturn true\n")
        yield "\n".join(checks)


def stage(folder):
    from projections import selected
    import re
    root=Path.cwd().parent
    folder.mkdir(exist_ok=True,parents=True)
    shutil.copyfile(root/"types.lsrk",folder/"types.lsrk")
    for name in ("radix","pull","text","number","fields","json"):
        p=root/"vendor/base"/(name+".lsrk")
        shutil.copyfile(p,folder/p.name)
    parts=[selected((root/"catalogue_inputs/recipe.lsrk").read_text(),"at_ci_equal at_catalogue_declared")]
    for stem in ("input_names","source_roots","audit_sets","audit_manifests","cargo_messages","audit_wire"):
        parts.append((root/"shared"/(stem+".lsrk")).read_text())
    for stem in ("audit_environment","dependency_rule","dependency_path","normalized_path","audit_location",
                 "audit_directives","audit_plan"):
        parts.append(Path(stem+".lsrk").read_text())
    body=re.sub(r'^from .*\n|^@export_abi\n|^pub ', '', "\n".join(parts),flags=re.M)
    head='''from "types.lsrk" import AtSpan
from "text.lsrk" import base_validate
from "pull.lsrk" import base_pull
from "json.lsrk" import base_json, base_unquote
'''
    body=head+body+"\n"+Path("oracle/plan_expect.lsrk").read_text()
    tests=list(cases())+private_cases()
    (folder/"plan_test.lsrk").write_text(body+"\n"+"\n".join(tests))
    return len(tests)


def replay(folder,env,wasm):
    import native_report
    n=stage(folder)
    native_report.run(folder,env,"plan_test.lsrk",n)
    print("Audit plans on all three arms",n,flush=True)
    if wasm:
        s=(folder/"plan_test.lsrk").read_text()
        (folder/"plan_wasm.lsrk").write_text(s.replace("pub fn test_","@export_abi\npub fn test_"))
        subprocess.run([env["LASER"],"build","plan_wasm.lsrk","--release","--lean","--target=wasm32","-o","plan.wasm"],cwd=folder,env=env,check=True)
        subprocess.run(["node",Path.cwd().parent/"oracle/wasm.js",folder/"plan.wasm",str(n)],env=env,check=True)
    return n

def private_cases():
    # Selectively shorten one scratch or result loan. A retry must not
    # leak a previously selected path or silently drop a completion.
    output,files=list(examples())[-1]
    choices=[("tape",0),("canonical",0),("file",0),("record",1),
             ("package",0),("source",0),("path",0),("scratch",1),
             ("decoded",0),("reply",2),("reply",3),("dst",0)]
    helper=Path("oracle/plan_expect.lsrk").read_text().split("\tif got!=")[0]
    helper=helper.replace("audit_expect(","audit_short(").replace("code: u32, want: Slice[u8], reads: u32, ends: Slice[u8]","slot: u32").replace(" -> bool:"," -> u32:")
    before=[]
    import re
    for var in dict(choices):
        n=re.search(r"var "+var+r": FixedArray\[u(?:8|32),(\d+)\]",helper)[1]
        before.append(f"\tvar limit_{var}: u32={n}")
        for j,(name,limit) in enumerate(choices):
            if name==var:before.append(f"\tif slot=={j}: limit_{var}={limit}")
        helper=helper.replace(f"edit {var}: {var}.as_mut_slice()",f"edit {var}: {var}.as_mut_slice().take_mut(limit_{var})")
    helper=helper.replace("\tlet got=", "\n".join(before)+"\n\tlet got=")+"\treturn got\n"
    answers=[files["build/deps/x.d"].encode(),b"",files["build/x/output"].encode()]
    cuts=[0]+[len(b"".join(answers[:i+1])) for i in range(3)]
    code=["pub fn test_at_plan_short() -> bool:", "\tfacets fuel",
          "\tlet output="+literal(output.encode()),"\tlet data="+literal(b"".join(answers)),
          "\tvar cuts: FixedArray[u32,4]=fixed_new()"]
    code.extend(f"\tcuts[{i}]={n}" for i,n in enumerate(cuts))
    code.extend([f"\tfor i in 0..<{len(choices)}:",
                 "\t\tif audit_short(output:, data:, cuts: cuts.as_slice(), slot: i)!=4: return false",
                 "\treturn audit_short(output:, data:, cuts: cuts.as_slice(), slot: 99)==0\n"])
    protocol="""pub fn test_at_plan_cuts() -> bool:
	facets fuel
	var cuts: FixedArray[u32,4]=fixed_new()
	let output=b""
	if audit_short(output:, data: b"", cuts: cuts.as_slice().take(0), slot: 99)!=5: return false
	if audit_short(output:, data: b"x", cuts: cuts.as_slice(), slot: 99)!=5: return false
	cuts[0]=1
	if audit_short(output:, data: b"", cuts: cuts.as_slice(), slot: 99)!=5: return false
	cuts[0]=0
	cuts[1]=1
	if audit_short(output:, data: b"", cuts: cuts.as_slice(), slot: 99)!=5: return false
	return audit_short(output:, data: b"", cuts: cuts.as_slice().take(1), slot: 99)==3
"""
    return [helper+"\n".join(code),protocol]
