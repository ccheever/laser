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
    yield case(artifact(package_id=""),script(package_id=""),extra={"build/x/output":""})
    yield case(artifact(manifest_path=""))
    yield case(artifact(target={"src_path":""}),dep="x: /w/pkg")
    yield case(artifact(filenames=[""]))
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
    tests=list(cases())+private_cases()+list(capacity_cases())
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


def capacity_cases():
    # Probe each independently resizable loan with prefix completions.
    # Lengths are byte counts, including the empty-string cases.
    def artifact(**extra):
        return dict(dict(reason="compiler-artifact",package_id="x",manifest_path="/w/p/m",
                    target={"src_path":"/w/p/src"},filenames=["deps/libx.a"]),**extra)
    def script(**extra):
        return dict(dict(reason="build-script-executed",package_id="x",out_dir="build/a/out"),**extra)
    def output(*messages):
        return b"\n".join(json.dumps(m,separators=(",",":")).encode() for m in messages)
    normal=output(artifact())
    both=output(artifact(),script())
    data=b"x: p/src"
    cols=["tape","canonical","file","package","source","decoded","record","path","scratch","reply","dst"]
    fixtures=[
        (b"",[],[("reply",2,4),("reply",3,3),("dst",0,4),("dst",len(b"Cargo reported no compiler dependency records"),3)]),
        (normal,[],[("file",1,4),("file",6,4),("file",8,4),("file",11,1),
                      ("package",4,1),("record",8,1),("scratch",7,4),("dst",7,4),("dst",8,1)]),
        (normal,[data],[("path",8,0),("scratch",8,0),("reply",4,0),("dst",8,0),("dst",7,4)]),
        (output(artifact(),script(out_dir="")),[data],[("file",96,2)]),
        (normal,[data,b""],[("reply",32,5)]),
        (normal,[b"bad"],[("dst",1,4)]),
        (normal,[b"x: /x"],[("reply",3,4)]),
        (both,[b"x: /x",b"",b"cargo:rerun-if-env-changed=z"],[("dst",2,4)]),
        (normal,[b"x: p/src"],[("path",1,4)]),
        (output(artifact(manifest_path="p/m",target={"src_path":"p/s"})),[b"x: s"],[("path",3,4)]),
        (output(artifact(),script(out_dir="abcdefghijk")),[data],[("file",11,2)]),
        (normal,[b"x: /longer/name"],[("path",3,4),("path",12,0)]),
        (normal,[b"x: src"],[("path",6,4)]),
        (normal,[b"x: src much-longer"],[("path",8,4)]),
        (normal,[b"x: p/src much-longer"],[("path",8,4)]),
        (normal,[b"x: p/srczzzz"],[("path",96,3)]),
        (output(artifact(filenames=["/"])),[],[("dst",1,4),("dst",len(b"Cargo artifact lacks its directory"),3)]),
        (both,[data],[("record",9,4),("record",len(b"build/a/run/stdout"),2)]),
        (both,[data,b"",b"cargo:rerun-if-env-changed=z"],[("dst",2,4)]),
        (both,[data,b"",b"cargo:rerun-if-changed=longer"],[("path",8,4)]),
        (output(artifact(),script(out_dir="a/very/long/subdirectory")),[data],[("file",11,4)]),
    ]
    import re
    helper=Path("oracle/plan_expect.lsrk").read_text().split("\tif got!=")[0]
    helper=helper.replace("audit_expect(","audit_limited(").replace("code: u32, want: Slice[u8], reads: u32, ends: Slice[u8]","slot, cap: u32").replace(" -> bool:"," -> u32:")
    limits=[]
    for j,var in enumerate(cols):
        n=re.search(r"var "+var+r": FixedArray\[u(?:8|32),(\d+)\]",helper)[1]
        limits.extend([f"\tvar size_{var}: u32={n}",f"\tif slot=={j}: size_{var}=cap"])
        helper=helper.replace(f"edit {var}: {var}.as_mut_slice()",f"edit {var}: {var}.as_mut_slice().take_mut(size_{var})")
    helper=helper.replace("\tlet got=", "\n".join(limits)+"\n\tlet got=")+"\treturn got\n"
    for i,(stream,parts,checks) in enumerate(fixtures):
        code=[f"pub fn test_at_plan_capacity_{i}() -> bool:","\tfacets fuel",f"\tvar cuts: FixedArray[u32,{len(parts)+1}]=fixed_new()",
              "\tlet output="+literal(stream),"\tlet data="+literal(b"".join(parts))]
        for j in range(len(parts)):code.append(f"\tcuts[{j+1}]={len(b''.join(parts[:j+1]))}")
        for column,limit,want in checks:
            code.append(f"\tif audit_limited(output:, data:, cuts: cuts.as_slice(), slot: {cols.index(column)}, cap: {limit})!={want}: return false")
        code.append("\treturn true\n")
        yield (helper if not i else "")+"\n".join(code)
    yield r'''pub fn test_at_plan_order_encoding() -> bool:
	facets fuel
	var rows: Arena[AtInputName]=arena_new(0)
	var keys: Arena[u8]=arena_new(0)
	var buf: FixedArray[u8,5]=fixed_new()
	for i in 0..<5:
		if at_audit_key(edit rows:, edit keys:, path: b"\x00\x01\x02", edit buf: buf.as_mut_slice().take_mut(i))!=2: return false
	if at_audit_key(edit rows:, edit keys:, path: b"\x00\x01\x02", edit buf: buf.as_mut_slice())!=1: return false
	return buf.as_slice().eq_at(0,b"\x01\x01\x01\x02\x02")
'''
    yield r'''pub fn test_at_plan_resolve_limits() -> bool:
	facets fuel
	var path: FixedArray[u8,3]=fixed_new()
	var normalized: FixedArray[u8,3]=fixed_new()
	if at_audit_resolves(base: b"a", first: b"b", source: b"a/b", edit path: path.as_mut_slice().take_mut(2), edit normalized: normalized.as_mut_slice())!=2: return false
	if at_audit_resolves(base: b"a", first: b"b", source: b"a/b", edit path: path.as_mut_slice(), edit normalized: normalized.as_mut_slice().take_mut(1))!=2: return false
	if at_audit_resolves(base: b"a", first: b"b", source: b"a/b", edit path: path.as_mut_slice(), edit normalized: normalized.as_mut_slice())!=1: return false
	if at_audit_resolves(base: b"a", first: b"b", source: b"a", edit path: path.as_mut_slice(), edit normalized: normalized.as_mut_slice())!=0: return false
	return at_audit_resolves(base: b"", first: b".", source: b"", edit path: path.as_mut_slice(), edit normalized: normalized.as_mut_slice())==1
'''
    yield r'''pub fn test_at_plan_private_loans() -> bool:
	facets fuel
	var paths: Arena[AtInputName]=arena_new(0)
	var keys: Arena[u8]=arena_new(0)
	var spans: Arena[AtSpan]=arena_new(0)
	var bytes: Arena[u8]=arena_new(0)
	var records: Arena[AtInputName]=arena_new(0)
	var path: FixedArray[u8,4]=fixed_new()
	var scratch: FixedArray[u8,4]=fixed_new()
	var tape: FixedArray[u32,1]=fixed_new()
	var reply: FixedArray[u32,3]=fixed_new()
	var dst: FixedArray[u8,4]=fixed_new()
	if at_audit_publish(paths:, spans:, bytes:, records:, edit reply: reply.as_mut_slice().take_mut(2), edit dst: dst.as_mut_slice())!=4: return false
	if at_audit_publish(paths:, spans:, bytes:, records:, edit reply: reply.as_mut_slice(), edit dst: dst.as_mut_slice())!=0: return false
	if at_audit_script_paths(value: b"cargo:rerun-if-changed=x", dir: b"", edit paths:, edit path_keys: keys, edit spans:, edit bytes:, edit path: path.as_mut_slice(), edit scratch: scratch.as_mut_slice(), edit tape: tape.as_mut_slice(), edit reply: reply.as_mut_slice(), edit dst: dst.as_mut_slice())!=4: return false
	if at_audit_add_path(edit rows: paths, edit keys:, edit spans:, edit bytes:, base: b"", name: b"abcde", edit path: path.as_mut_slice(), edit key: scratch.as_mut_slice()): return false
	return at_audit_add_path(edit rows: paths, edit keys:, edit spans:, edit bytes:, base: b"", name: b"abcd", edit path: path.as_mut_slice(), edit key: scratch.as_mut_slice())
'''

    yield r'''pub fn test_at_plan_short_path_arena() -> bool:
	facets fuel
	var paths: Arena[AtInputName]=arena_new(0)
	var keys: Arena[u8]=arena_new(0)
	var spans: Arena[AtSpan]=arena_new(0)
	var bytes: Arena[u8]=arena_new(1)
	var path: FixedArray[u8,4]=fixed_new()
	var scratch: FixedArray[u8,4]=fixed_new()
	if at_audit_add_path(edit rows: paths, edit keys:, edit spans:, edit bytes:, base: b"", name: b"abcd", edit path: path.as_mut_slice(), edit key: scratch.as_mut_slice()): return false
	return bytes.len==1 and spans.len==0
'''
    # Exercise a failed allocation from the production planner. The
    # private copy changes only the arena limit and the function name.
    planner=Path("audit_plan.lsrk").read_text()
    planner=planner[planner.index("pub fn at_audit_plan("):].replace("pub fn at_audit_plan(","fn audit_one_manifest_byte(",1)
    limit="var manifests: Arena[AtInputName]=arena_new(0)"
    assert planner.count(limit)==1
    planner=planner.replace(limit,limit.replace("(0)","(1)"))
    restricted=helper.replace("audit_limited(","audit_limited_manifest(").replace("at_audit_plan(","audit_one_manifest_byte(")
    yield planner+"\n"+restricted+f'''pub fn test_at_plan_short_manifest_arena() -> bool:
	facets fuel
	var cuts: FixedArray[u32,1]=fixed_new()
	return audit_limited_manifest(output: {literal(normal)}, data: b"", cuts: cuts.as_slice(), slot: 20, cap: 0)==4
'''
