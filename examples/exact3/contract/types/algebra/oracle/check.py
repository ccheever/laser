"""Stage the algebra as a standalone K graph and replay the original Rust answers."""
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
    files=[base/"vendor/base/text.lsrk",base/"vendor/base/fields.lsrk",base/"vendor/base/number.lsrk",base/"shared.lsrk"]
    files.extend(group/p for p in (group/"sources.txt").read_text().splitlines())
    report["inputs"]={str(p.relative_to(group) if p.is_relative_to(group) else Path("..")/p.relative_to(base)):ctx.sha(p) for p in files}
    import pieces
    syntax=[*list(pieces.LITERAL.items()),(pieces.SPELLING,["cs_tree_lower","cs_tree_case_eq","cs_one_spelling_edit","cs_suggestion"])]
    report["inputs"].update({"../"+str(p):ctx.sha(p) for p,_ in syntax})
    return pieces.select(syntax)+"\n"+"\n".join(re.sub(r"(?m)^from .*\n","",p.read_text().replace("@export_abi\n","")) if not p.is_relative_to(group) else p.read_text() for p in files)

def harvest():
    ctx.step("reference")
    report['rustc_version']=ctx.run("rustc","--version",cwd=ctx.rust).strip()
    assert report['rustc_version'].startswith('rustc 1.100.1 ')
    import debug
    ctx.run("rustc","-O",oracle/"debug.rs","-o",work/"debug",cwd=ctx.rust)
    assert debug.table(ctx.run("./debug"),ctx.lit)==(group/"escape.lsrk").read_text()
    report["debug_scalars"]=0x110000-0x800
    ctx.build_reference()
    src=work/"reference"
    shutil.copytree(ctx.src,src)
    shutil.copy(oracle/"harvest.rs",src)
    shutil.copy(oracle/"list_cases.rs",src)
    shutil.copy(oracle/"length_input.rs",src)
    shutil.copy(oracle/"ty_input.rs",src)
    shutil.copy(oracle/"tag_input.rs",src)
    shutil.copy(oracle/"enum_input.rs",src)
    with (src/"lib.rs").open("a") as stream:
        stream.write("\nmod harvest;\nfn main(){harvest::run();}\n")
    args=[x for lib in ctx.REFERENCE[1:] for x in ("--extern",ctx.external(lib.replace("-","_")))]
    ctx.run("rustc","--edition=2021","-O","-Clto=thin","-Cpanic=abort",src/"lib.rs",
            *ctx.dependencies(),*args,"-o",work/"harvest",cwd=ctx.rust)
    return ctx.run("./harvest")

def cases():
    data=(oracle/"vectors.tsv").read_text()
    rows=list(csv.reader(data.splitlines(),delimiter="\t"))
    body=(oracle/"cases.lsrk").read_text()
    for i,(op,p,a,b,c,d,code,out) in enumerate(rows):
        if i%6==0:
            if i:body+="\treturn true\n"
            body+=f"\npub fn test_ct_ag_{i}() -> bool:\n\tvar dst: FixedArray[u8, 1024]=fixed_new()\n"
        args=[ctx.lit(bytes.fromhex(v)) for v in (p,a,b,c,d,out.removesuffix("!"))]
        body+=f"\tif not ct_ag_test_{op}(raw: {args[0]}, a: {args[1]}, b: {args[2]}, c: {args[3]}, d: {args[4]}, code: {code}, expected: {args[5]}, edit dst: dst.as_mut_slice()): return false\n"
    return body+"\treturn true\n",len(rows)

def wasm(src,n,mutant=False):
    path=work/"cases.lsrk"
    path.write_text(src)
    if not mutant:report["wasm"]=ctx.verify(path,"--target=wasm32")
    ctx.run(ctx.laser,"build",path,"--release","--lean","--target=wasm32","-o","test.wasm")
    if mutant:
        try:count=subprocess.check_output(["node",base/"oracle/wasm.js",work/"test.wasm"],text=True,timeout=8)
        except subprocess.TimeoutExpired:
            with open(os.environ['CT_TIMEOUTS'],'a') as f:print(group.name,file=f)
            raise
    else:count=ctx.run("node",base/"oracle/wasm.js",work/"test.wasm")
    assert int(count)==n
    if not mutant:report["wasm"]["passed"]=n

def replay(code):
    tests,count=cases()
    n=tests.count("pub fn test_ct_")
    if sys.argv[1:]==["mutant"]:return wasm(code+tests,n,True)
    stage=ctx.step("rung2")
    path=work/"cases.lsrk"
    path.write_text(code+tests)
    result=json.loads(ctx.run(ctx.laser,"test",path,"--json"))
    assert result["ok"] and result["passed"]==n and set(result["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    stage.update(vectors=count,tests=n,arms=result["arms"],rejected=[],sha256=ctx.sha(oracle/"vectors.tsv"))
    print(count,"vectors",n,"tests per arm")
    for line in (oracle/"mutations.tsv").read_text().splitlines():
        label,old,new=line.split("\t")
        old,new=(s.replace("\\n","\n") for s in (old,new))
        assert code.count(old)==1,(label,old)
        path.write_text(code.replace(old,new)+tests)
        result=json.loads(ctx.run(ctx.laser,"test",path,"--json",reject=True))
        assert result["failed"]>0,label
        stage["rejected"].append(label)
        print("rejected",label)
    ctx.step("target")
    wasm(code+tests,n)
    print("Wasm",n)

def build(code):
    stage=ctx.step("rung1")
    path=work/"algebra.lsrk"
    path.write_text(code)
    stage["native"]=ctx.verify(path)
    abi=work/"abi"
    abi.mkdir()
    ctx.run(ctx.laser,"build",path,"--release","--lean","--static-lib",work/"libalgebra.a","--emit-abi",abi)
    print(stage["native"])
    ctx.run("rustc","--edition=2021","--crate-type=rlib","--crate-name","algebra_ffi","-O",abi/"algebra.rs",
            "-Lnative="+str(work),"-lstatic=algebra","-o",work/"libalgebra_ffi.rlib",cwd=ctx.rust)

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
            "--extern",f"algebra_ffi={work}/libalgebra_ffi.rlib","-o",work/"roster",cwd=ctx.rust)
    stage["per_entry"]=int(ctx.run("./roster"))
    stage["generator"]=ctx.sha(oracle/"generated.rs")
    assert stage["per_entry"]>=1_000_000
    print("Generated roster and display",stage["per_entry"])

def integrated():
    tree=overlay()
    if not sys.argv[1:]:
        import bypass
        bypass.compare(ctx,oracle,tree)
        generated(tree)
    stage=ctx.step("rung3")
    stage["bypassed"]=[p.name for p in sorted((oracle/"adapter").glob("*.rs")) if (ctx.src/p.name).is_file()]
    stage["adapter"]={p.name:ctx.sha(p) for p in sorted((oracle/"adapter").glob("*.rs"))}
    packages=["contract-types","contract-analyze"]
    expected=baseline(ctx.run,ctx.rust,work,packages)
    actual=[]
    os.environ["RUSTFLAGS"]=os.environ["RUSTDOCFLAGS"]=f"-Ldependency={work} --extern algebra_ffi={work}/libalgebra_ffi.rlib"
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
    code=source()
    mode=sys.argv[1:]
    if mode==["mutant"]:return replay(code)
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
    print("Algebra passed")
if __name__=="__main__":main()
