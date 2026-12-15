"""Stage the calls as a standalone K graph and replay the original Rust answers."""
import csv,hashlib,json,os,re,shutil,sys,subprocess
from pathlib import Path
group=Path.cwd()
base=Path(os.environ["CT_PARENT"])
sys.path.insert(0,str(base/"oracle"))
os.chdir(base)
import run as ctx
from integrate import mirror, baseline, outcomes
work=ctx.work
report=ctx.report
oracle=group/"oracle"

def source():
    files=[base/"vendor/base/text.lsrk",base/"shared.lsrk",base/"algebra/support.lsrk"]
    files.extend(base/p for p in ["vendor/base/fields.lsrk","vendor/base/number.lsrk"])
    import pieces
    extras=[(Path("algebra/ids.lsrk"),["ct_ag_decimal"]),(Path("checks/cycles.lsrk"),["ct_ck_bucket"]),
            (Path("lead/shadows.lsrk"),["CT_STANDARD_NAMES"]),
            (pieces.SPELLING,["cs_tree_lower","cs_tree_case_eq","cs_one_spelling_edit"]),
            *pieces.LITERAL.items(),
            (pieces.SYNTAX/"lex/grammar_table.lsrk",["CS_HOST_COMMANDS"]),
            (pieces.SYNTAX/"members/idioms.lsrk",["cs_refusal","CS_NOW_REFUSED"])]
    files.extend(group/p for p in (group/"sources.txt").read_text().splitlines())
    report["inputs"]={str(p.relative_to(group) if p.is_relative_to(group) else Path("..")/p.relative_to(base)):ctx.sha(p) for p in files}
    report["inputs"].update({"../"+str(p):ctx.sha(p) for p,_ in extras})
    return pieces.select(extras)+"\n"+"\n".join(re.sub(r"(?m)^from .*\n","",p.read_text().replace("@export_abi\n","")) if not p.is_relative_to(group) else p.read_text() for p in files)

def harvest():
    ctx.step("reference")
    report['rustc_version']=ctx.run("rustc","--version",cwd=ctx.rust).strip()
    assert report['rustc_version'].startswith('rustc 1.100.1 ')
    ctx.build_reference()
    src=work/"reference"
    shutil.copytree(ctx.src,src)
    for path in oracle.glob("*.rs"):shutil.copy(path,src)
    import observe
    observe.instrument(src)
    observe.refinement(src)
    observe.actions(src)
    with (src/"actions.rs").open("a") as f:f.write('\ninclude!("act_probes.rs");\n')
    with (src/"calls.rs").open("a") as f:f.write('\ninclude!("ca_probes.rs");\n')
    with (src/"lib.rs").open("a") as stream:
        stream.write("\nmod harvest;\nfn main(){harvest::run();}\n")
    args=[x for lib in ctx.REFERENCE[1:] for x in ("--extern",ctx.external(lib.replace("-","_")))]
    ctx.run("rustc","--edition=2021","-O","-Clto=thin","-Cpanic=abort","--cfg","record_vectors",src/"lib.rs",
            *ctx.dependencies(),*args,"-o",work/"harvest",cwd=ctx.rust)
    return ctx.run("./harvest")

def cases():
    data=(oracle/"vectors.tsv").read_text()
    rows=list(csv.reader(data.splitlines(),delimiter="\t"))
    body=(oracle/"cases.lsrk").read_text()
    for name in sorted(set(r[0] for r in rows)):
        body+=f"""
fn ct_calls_test_{name}(raw,a,b,c,d: Slice[u8], code: u32, expected: Slice[u8], edit dst: Slice[u8]) -> bool:
	var p: FixedArray[u32, 768]=fixed_new()\n\tvar h: FixedArray[u32, 768]=fixed_new()
	let n=ct_calls_words(raw:, edit p: p.as_mut_slice())
	let got=ct_calls_{name}(p: p.as_slice().take(n), a:, b:, c:, d:, edit h: h.as_mut_slice(),edit dst:)
	return ct_calls_same(got:, code:, expected:, dst:)
"""
    for i,(op,p,a,b,c,d,code,out) in enumerate(rows):
        if i%6==0:
            if i:body+="\treturn true\n"
            body+=f"\npub fn test_ct_calls_{i}() -> bool:\n\tvar dst: FixedArray[u8, 1024]=fixed_new()\n"
        args=[ctx.lit(bytes.fromhex(v)) for v in (p,a,b,c,d,out.removesuffix("!"))]
        body+=f"\tif not ct_calls_test_{op}(raw: {args[0]}, a: {args[1]}, b: {args[2]}, c: {args[3]}, d: {args[4]}, code: {code}, expected: {args[5]}, edit dst: dst.as_mut_slice()): return false\n"
    return body+"\treturn true\n",len(rows)

def wasm(src,n):
    path=work/"cases.lsrk"
    path.write_text(src)
    report["wasm"]=ctx.verify(path,"--target=wasm32")
    ctx.run(ctx.laser,"build",path,"--release","--lean","--target=wasm32","-o","test.wasm")
    count=int(ctx.run("node",base/"oracle/wasm.js",work/"test.wasm"))
    assert count==n
    report["wasm"]["passed"]=n

def direct_mutation(code):
    # The ordinary three-arm and Wasm replay still runs every K test.
    probes=(oracle/"cases.lsrk").read_text()
    path=work/"mutant.lsrk"
    path.write_text(code+probes)
    ctx.run(ctx.laser,"build",path,"--release","--lean","--target=wasm32","-o","direct.wasm")
    def node(script,*args):
        try:
            return subprocess.check_output(["node",base/"oracle"/script,work/"direct.wasm",*args],text=True,timeout=8)
        except subprocess.TimeoutExpired:
            with open(os.environ["CT_TIMEOUTS"],"a") as f:print(group.name,file=f)
            raise
    n=probes.count("pub fn test_ct_")
    if n:assert int(node("wasm.js"))==n
    vectors=oracle/"vectors.tsv"
    result=json.loads(node("direct.js","calls",vectors))
    assert result["operations"] and result["vectors"]==len(vectors.read_text().splitlines())

def replay(code):
    tests,count=cases()
    n=tests.count("pub fn test_ct_")
    stage=ctx.step("rung2")
    path=work/"cases.lsrk"
    path.write_text(code+tests)
    result=json.loads(ctx.run(ctx.laser,"test",path,"--json"))
    assert result["ok"] and result["passed"]==n and set(result["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    stage.update(vectors=count,tests=n,arms=result["arms"],rejected=[],sha256=ctx.sha(oracle/"vectors.tsv"))
    print(count,"vectors",n,"tests per arm")
    import faults
    faults.check(ctx,code,oracle,stage)
    wasm(code+tests,n)
    print("Wasm",n)

def build(code):
    stage=ctx.step("rung1")
    path=work/"calls.lsrk"
    path.write_text(code)
    stage["native"]=ctx.verify(path)
    abi=work/"abi"
    abi.mkdir()
    ctx.run(ctx.laser,"build",path,"--release","--lean","--static-lib",work/"libcalls.a","--emit-abi",abi)
    print(stage["native"])
    ctx.run("rustc","--edition=2021","--crate-type=rlib","--crate-name","calls_ffi","-O",abi/"calls.rs",
            "-Lnative="+str(work),"-lstatic=calls","-o",work/"libcalls_ffi.rlib",cwd=ctx.rust)

def overlay():
    tree=work/"integration"
    mirror(ctx.rust,tree,{"contract","Cargo.lock","Cargo.toml","target"})
    for p in ["Cargo.toml","Cargo.lock"]:shutil.copy(ctx.rust/p,tree)
    mirror(ctx.rust/"contract",tree/"contract",{"types"})
    types=tree/"contract/types"
    shutil.copytree(ctx.rust/"contract/types",types)
    from install import install
    install(types/"src",group,ctx.src)
    return tree

def generated(tree):
    stage=ctx.step("generated")
    ctx.build_reference()
    src=work/"generated"
    shutil.copytree(tree/"contract/types/src",src)
    shutil.copy(oracle/"generated.rs",src)
    with (src/"lib.rs").open("a") as f:
        f.write("\nmod generated; fn main(){generated::run()}\n")
    args=[x for lib in ctx.REFERENCE for x in ("--extern",ctx.external(lib.replace("-","_")))]
    ctx.run("rustc","--edition=2021","-O","-Clto=thin","-Cpanic=abort",src/"lib.rs",*ctx.dependencies(),*args,
            "--extern",f"calls_ffi={work}/libcalls_ffi.rlib","-o",work/"roster",cwd=ctx.rust)
    stage["per_entry"]=int(ctx.run("./roster"))
    stage["generator"]=ctx.sha(oracle/"generated.rs")
    assert stage["per_entry"]>=1_000_000
    print("Generated selectors",stage["per_entry"])

def integrated():
    tree=overlay()
    if not sys.argv[1:]:
        import bypass
        bypass.compare(ctx,oracle,tree)
        generated(tree)
    stage=ctx.step("rung3")
    stage["bypassed"]=[path for path in ["tasks.rs","tasks/sequences.rs","posts.rs","calls.rs","actions.rs"]
                       if ctx.sha(ctx.src/path)!=ctx.sha(tree/"contract/types/src"/path)]
    stage["adapter"]={p.name:ctx.sha(p) for p in sorted((oracle/"adapter").glob("*.rs"))}
    packages=["contract-types","contract-analyze"]
    expected=baseline(ctx.run,ctx.rust,work,packages)
    actual=[]
    os.environ["RUSTFLAGS"]=os.environ["RUSTDOCFLAGS"]=f"-Ldependency={work} --extern calls_ffi={work}/libcalls_ffi.rlib"
    for pkg in packages:
        out=ctx.run("cargo","test","--offline","--locked","-p",pkg,cwd=tree)
        (work/(pkg+".log")).write_text(out)
        verdict=re.findall(r"test result: ok\. (\d+) passed; 0 failed; (\d+) ignored",out)
        actual.extend(outcomes(out))
        count=sum(int(r[0]) for r in verdict)
        assert count>0 and all(r[1]=='0' for r in verdict)
        stage[pkg]=count
        print(pkg,count)
    assert sorted(actual)==expected

def main():
    mode=sys.argv[1:]
    if mode!=['harvest']:code=source()
    if mode==["mutant"]:return direct_mutation(code)
    import neighbors
    report["edit_neighborhoods"]=neighbors.check(base,group)
    if mode==["bench"]:
        import bench
        build(code)
        return bench.measure(ctx,overlay(),oracle)
    if mode==["build"]:return build(code)
    if mode==["generated"]:build(code);return generated(overlay())
    if mode==["overlay"]:build(code);return integrated()
    if mode==["test"]:return replay(code)
    vectors=harvest()
    if mode==["skip"]:
        import bypass
        build(code)
        return bypass.compare(ctx,oracle,overlay())
    if mode==["harvest"]:
        (work/"vectors.tsv").write_text(vectors)
        print("Harvested",len(vectors.splitlines()))
        return
    assert (oracle/"vectors.tsv").read_text()==vectors
    replay(code)
    build(code)
    integrated()
    assert ctx.sha(Path(ctx.laser))==report["compiler_sha256"]
    (group/"evidence.json").write_text(json.dumps(report,indent=2)+"\n")
    print("Calls passed")
if __name__=="__main__":main()
