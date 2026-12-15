"""Stage the facts as a standalone K graph and replay the original Rust answers."""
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
    import pieces
    extras=[(Path("vendor/base/number.lsrk"),["base_digits"]),
            (Path("algebra/ids.lsrk"),["ct_ag_decimal"]),
            (Path("checks/cycles.lsrk"),["ct_ck_bucket"]),
            (Path("calls/schedule.lsrk"),["ct_ca_selector"])]
    names=(group/"sources.txt").read_text().splitlines()
    if "interval.lsrk" in names:extras+=pieces.FACT_MATH+[pieces.DATA_VALUES[0]]
    if "describe.lsrk" in names:extras+=pieces.CHECK_NUM+pieces.FACT_TEXT
    if "store.lsrk" in names and "evaluate.lsrk" not in names:extras.append((Path("data/bytes.lsrk"),["ct_data_read"]))
    if "evaluate.lsrk" in names:
        extras.extend([(Path("data/bytes.lsrk"),["ct_data_read","ct_data_word"]),
                       (Path("data/diagnostic.lsrk"),["ct_dt_finish"]),
                       (Path("data/value.lsrk"),["ct_dt_bits"]),
                       (Path("data/bindings.lsrk"),["ct_dt_decode","ct_dt_bad_count","ct_dt_bad_value"])])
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
    with (src/"refinements/mod.rs").open("a") as stream:
        stream.write('\ninclude!("../domain_cases.rs");\n')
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
fn ct_facts_test_{name}(raw,a,b,c,d: Slice[u8], code: u32, expected: Slice[u8], edit dst: Slice[u8]) -> bool:
	var p: FixedArray[u32, 768]=fixed_new()\n\tvar h: FixedArray[u32, 768]=fixed_new()
	let n=ct_facts_words(raw:, edit p: p.as_mut_slice())
	let got=ct_facts_{name}(p: p.as_slice().take(n), a:, b:, c:, d:, edit h: h.as_mut_slice(),edit dst:)
	return ct_facts_same(got:, code:, expected:, dst:)
"""
    for i,(op,p,a,b,c,d,code,out) in enumerate(rows):
        if i%6==0:
            if i:body+="\treturn true\n"
            body+=f"\npub fn test_ct_facts_{i}() -> bool:\n\tvar dst: FixedArray[u8, 1024]=fixed_new()\n"
        args=[ctx.lit(bytes.fromhex(v)) for v in (p,a,b,c,d,out.removesuffix("!"))]
        body+=f"\tif not ct_facts_test_{op}(raw: {args[0]}, a: {args[1]}, b: {args[2]}, c: {args[3]}, d: {args[4]}, code: {code}, expected: {args[5]}, edit dst: dst.as_mut_slice()): return false\n"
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
    result=json.loads(node("direct.js","facts",vectors))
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
    path=work/"facts.lsrk"
    path.write_text(code)
    stage["native"]=ctx.verify(path)
    abi=work/"abi"
    abi.mkdir()
    ctx.run(ctx.laser,"build",path,"--release","--lean","--static-lib",work/"libfacts.a","--emit-abi",abi)
    print(stage["native"])
    ctx.run("rustc","--edition=2021","--crate-type=rlib","--crate-name","facts_ffi","-O",abi/"facts.rs",
            "-Lnative="+str(work),"-lstatic=facts","-o",work/"libfacts_ffi.rlib",cwd=ctx.rust)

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
    shutil.copytree(ctx.src,src)
    import generator
    stage["entries"]=generator.prepare(src,tree,oracle,(work/"abi/facts.rs").read_text())
    stage["setup"]=ctx.sha(oracle/"generator.py")
    args=[x for lib in ctx.REFERENCE for x in ("--extern",ctx.external(lib.replace("-","_")))]
    ctx.run("rustc","--edition=2021","-O","-Clto=thin","-Cpanic=abort",src/"lib.rs",*ctx.dependencies(),*args,
            "--extern",f"facts_ffi={work}/libfacts_ffi.rlib","-o",work/"roster",cwd=ctx.rust)
    stage["per_entry"]=int(ctx.run("./roster"))
    stage["generator"]={n:ctx.sha(oracle/n) for n in ("generated.rs","generated_probe.rs")}
    assert stage["per_entry"]>=1_000_000
    print("Generated selectors",stage["per_entry"])

def integrated():
    tree=overlay()
    if not sys.argv[1:]:
        import bypass
        bypass.compare(ctx,oracle,tree)
        generated(tree)
    stage=ctx.step("rung3")
    stage["bypassed"]=[path for path in ['refinements/domain.rs', 'refinements/eval.rs', 'refinements/mod.rs']
                       if ctx.sha(ctx.src/path)!=ctx.sha(tree/"contract/types/src"/path)]
    stage["adapter"]={str(p.relative_to(oracle/"adapter")):ctx.sha(p) for p in sorted((oracle/"adapter").rglob("*.rs"))}
    packages=["contract-types","contract-analyze"]
    expected=baseline(ctx.run,ctx.rust,work,packages)
    actual=[]
    os.environ["RUSTFLAGS"]=os.environ["RUSTDOCFLAGS"]=f"-Ldependency={work} --extern facts_ffi={work}/libfacts_ffi.rlib"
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
    print("Facts passed")
if __name__=="__main__":main()
