"""Build and test in fresh scratch. Save the executed commands and their results."""
import csv, hashlib, json, os, platform, re, shlex, shutil, subprocess, sys, tempfile
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
from sweep import sweep

env = os.environ
laser = env["LASER"]
rust = Path(env.get("RUST_TREE", "NO_RUST_INPUT"))
work = Path(tempfile.mkdtemp(dir=env["TMPDIR"],prefix="code."))
print(work,flush=True)
oracle = Path(__file__).resolve().parent
src = oracle.parent
release = Path(env["CARGO_TARGET_DIR"])/"release"
results = dict(host=platform.platform(), ok=False, rungs={"1":[],"2":[],"3":[]})
def compiler_pin():
    return env.get("K_PIN") or env.get("LASER_PIN") or env["LASER_COMMIT"]

def paths(value):
    for path,label in [(work,"$WORK"),(src,"$CODE"),(release,"$RELEASE"),(rust,"$RUST_TREE")]:
        value=value.replace(str(path),label)
    return value.replace(laser,"$LASER").replace(env.get("PLAN_RUSTC","@rustc@"),"$PLAN_RUSTC")

def run(rung,*cmd,cwd=work,fail=None,log=None):
    command=paths(shlex.join(list(map(str,cmd))))
    print(command[:170],flush=True)
    row=dict(command=command,cwd=paths(str(cwd)))
    if rung:
        results["rungs"][str(rung)].append(row)
    # Cargo progress goes to stderr even in JSON mode.
    stderr=subprocess.PIPE if "--message-format=json" in cmd else subprocess.STDOUT
    proc=subprocess.run(cmd,cwd=cwd,stdout=subprocess.PIPE,stderr=stderr,text=True)
    s=proc.stdout
    if proc.returncode and proc.stderr:
        s+=proc.stderr
    if log: (work/log).write_text(s)
    row["exit"]=proc.returncode
    if fail and proc.returncode and fail in s:
        row["rejected"]=fail
        row["output"]=next(line.strip() for line in s.splitlines() if fail in line)
        return s
    if proc.returncode or fail:
        print(s[-2400:])
        row["failure"]=s[-2400:]
        raise RuntimeError(command[:150])
    if "--json" in cmd:
        report=json.loads(s)
        assert report["ok"]
        if "passed" in report:
            assert set(report["arms"])=={"native-o3","native-asan-ubsan","pilot"}
            assert report["passed"] and not report["failed"]
            row.update(passed=report["passed"],arms=report["arms"])
        else:
            assert report["verification_mode"]=="lean4" and report["lean_certify_ok"]
            row.update(approved=report["lean_approved_sites"],sites=report["lean_total_sites"],residual=len(report["lean_residuals"]))
    return s

def build_reference():
    messages=run(2,"cargo","build","--offline","--locked","--release","--message-format=json",
                 "-p","exact-plan",cwd=rust)
    deps=set()
    plans=[]
    for line in messages.splitlines():
        message=json.loads(line)
        if message["reason"]!="compiler-artifact":
            continue
        for name in message["filenames"]:
            path=Path(name)
            if path.suffix==".rlib":
                deps.add(path.parent)
                if message["target"]["name"]=="exact_plan":
                    plans.append(path)
    plan,=plans
    return plan, sorted(deps)

def rustc(reference,name,*args):
    plan,deps=reference
    run(2,env["PLAN_RUSTC"],"--edition=2021","-Copt-level=3","-Cpanic=abort","-Ccodegen-units=1","-Clto=thin",
        oracle/(name+".rs"),"--extern","exact_plan="+str(plan),
        *["-Ldependency="+str(d) for d in deps],*args,"-o",name)

def embed(key,data):
    return 'const PLAN_CODE_'+key.upper()+': Slice[u8]=b"'+''.join('\\x%02x'%x for x in data)+'"\n'

def join(*files):
    return '\n'.join((src/(name+".lsrk")).read_text() for name in files)

def build(name,code,options=("--target=native64",)):
    path=name+".lsrk"
    (work/path).write_text(code)
    run(1,laser,"verify",path,*options,"--lean","--json",log=name+".json")
    run(1,laser,"build",path,*options,"--release","--lean","--emit-abi",name+"abi","--static-lib","lib"+name+".a")

def generate():
    from schema import projection
    (work/"schema.bin").write_bytes(projection(rust/"plan/tables/format.json"))
    shared=join("../vendor/base/text","../types","../entry","../reader")
    build("gen",shared+join("generate"))
    env["PLAN_SCHEMA"]=str(work/"genabi/gen.rs")
    run(1,env["PLAN_RUSTC"],"--edition=2021",oracle/"schema.rs","-L.","-lstatic=gen","-o","schema")
    run(1,"./schema")
    compiled=embed("layout",(work/"layout.bin").read_bytes())
    assert join("layout").endswith(compiled)
    return shared+compiled

def libraries(shared):
    shutil.copyfile(src/"patch.lsrk",work/"patch.lsrk")
    body=shared+join("../writer","../debug","../pool","bytecode","decode","check_code","asm","unsettled","page")
    code='from "patch.lsrk" import PlanCodePatch\n'+body
    build("code",code,())
    numbers=join("vendor/base/number","number")
    build("number",numbers)
    owner=join("patch")+body+numbers+join("generate","owner")
    names=re.findall(r"(?m)^(?:pub )?(?:fn|const|record|sum|owner) (\w+)",owner)
    assert len(names)==len(set(names))
    assert not set(re.findall(r"\b(plan_\w+)\(",owner)).difference(names)
    (work/"owner.lsrk").write_text(owner)
    run(1,laser,"verify","owner.lsrk","--lean","--json",log="owner.json")
    run(1,laser,"build","owner.lsrk","--owner","PlanCodeAssembler","--release","--lean","--emit-abi","ownerabi","--static-lib","libowner.a")
    return code,numbers

def main():
    if sys.argv[1:]==["build"]:
        shared=join("../vendor/base/text","../types","../entry","../reader")
        build("gen",shared+join("generate"))
        libraries(shared+join("layout"))
        return
    if sys.argv[1:] not in ([],["bench"]):
        raise SystemExit("usage: ./check.sh [bench|build]")
    results.update(compiler_pin=compiler_pin(),
                   compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
                   exact3_pin=env["EXACT3_PIN"],
                   rustc=run(2,env["PLAN_RUSTC"],"--version",cwd=rust).strip())
    reference=build_reference()
    shared=generate()
    portable=shared+join("bytecode","decode")
    if sys.argv[1:]==["bench"]:
        build("decode",portable)
        env["PLAN_CODE"]=str(work/"decodeabi/decode.rs")
        rustc(reference,"bench","-L.","-lstatic=decode")
        samples=run(0,"./bench")
        print(samples)
        (work/"bench.csv").write_text(samples)
        return
    fixture=(rust/"plan/tests/format.rs").read_text().split("#[test]")[0]
    (work/"fixtures.rs").write_text(fixture[fixture.index("use exact_plan"):])
    env["PLAN_FIXTURES"]=str(work/"fixtures.rs")
    env["STDLIB_INDEX"]=str(len(json.loads((rust/"plan/tables/format.json").read_bytes())["enums"]))
    rustc(reference,"vectors")
    run(2,"./vectors")
    assert sorted(f.name for f in work.glob("*.bin"))==sorted(f.name for f in (oracle/"vectors").glob("*.bin"))
    for f in work.glob("*.bin"):
        assert f.read_bytes()==(oracle/"vectors"/f.name).read_bytes(),f.name
    (work/"portable.lsrk").write_text(portable)
    run(1,laser,"verify","portable.lsrk","--target=wasm32","--lean","--json")
    run(1,laser,"build","portable.lsrk","--target=wasm32","--release","--lean","-o","portable.wasm")
    results["wasm_steps"]=int(run(2,"node",oracle/"wasm.js"))
    code,numbers=libraries(shared)
    env["PLAN_OWNER"]=str(work/"ownerabi/owner.rs")
    run(2,env["PLAN_RUSTC"],"--edition=2021",oracle/"owner.rs","-L.","-lstatic=owner","-o","test_owner")
    run(2,"./test_owner")
    tests=code+join("generate")
    from schema import count_vectors
    results["vectors"]={}
    for f in sorted(work.glob("*.bin")):
        data=f.read_bytes()
        results["vectors"][f.stem]=dict(count=count_vectors(f.stem,data),bytes=len(data),sha256=hashlib.sha256(data).hexdigest())
        if f.stem=="nums":
            numbers+=embed(f.stem,data)
        elif f.stem!="layout":
            tests+=embed(f.stem,data)
    tests+=join("oracle/replay","oracle/graph","oracle/pages","oracle/limits")
    numbers+=join("oracle/numbers")
    for name,source in [("test",tests),("numbers",numbers)]:
        (work/(name+".lsrk")).write_text(source)
        run(2,laser,"test",name+".lsrk","--json",log=name+".json")
    # One named mutation at a time alongside at most three kmutate workers.
    with ThreadPoolExecutor(max_workers=1) as executor:
        faults=executor.submit(sweep,src,work,results)
        named_mutations(tests,numbers)
        faults.result()
    from adapter.overlay import prepare,copy_reference,runtime
    results["stock_streams"]=runtime(run,work,copy_reference(work,rust),"stock-answers")
    results["rungs"]["3"][-1].update(passed=2,ignored=0,streams=results["stock_streams"])
    tree=prepare(run,work,rust)
    for path in [rust,tree]:
        for crate in ["exact-plan","exact-plan-analysis"]:
            log=run(3,"cargo","test","--offline","--locked","--release","-p",crate,cwd=path,log=path.name+"-"+crate+".log")
            counts=re.findall(r"test result: ok\. (\d+) passed; 0 failed; (\d+) ignored",log)
            assert counts
            total=[sum(map(int,col)) for col in zip(*counts)]
            assert total==([164,3] if crate=="exact-plan" else [28,0]),total
            results["rungs"]["3"][-1].update(passed=total[0],ignored=total[1])
    results["overlay_streams"]=runtime(run,work,tree,"k-answers")
    results["rungs"]["3"][-1].update(passed=2,ignored=0,streams=results["overlay_streams"])
    with (src/"coverage.csv").open() as f:
        rows=list(csv.DictReader(f))
    assert len(rows)==len({r["rust_path"] for r in rows})==4
    for row in rows:
        assert (rust/row["rust_path"]).read_bytes().count(b"\n")==int(row["rust_lines"])
    results["files"]={r["rust_path"]:3 for r in rows}
    assert results["compiler_pin"]==compiler_pin()
    assert results["compiler_sha256"]==hashlib.sha256(Path(laser).read_bytes()).hexdigest()
    results["shared_sha256"]={name:hashlib.sha256((src.parent/(name+".lsrk")).read_bytes()).hexdigest()
                              for name in ("vendor/base/text","types","entry","reader","writer","debug","pool")}
    results["ok"]=True

def named_mutations(tests,numbers):
    failures=[]
    for i,line in enumerate((oracle/"mutations.tsv").read_text().splitlines()):
        case,old,new=line.split("\t")
        source=numbers if case in ("numbers","numeric") else tests
        if source.count(old)!=1:
            failures.append((line,source.count(old)))
            continue
        # Compile the same library with only the test whose output must change.
        keep="pub fn test_plan_code_"+case+"("
        focused=re.sub(r"(?m)^pub fn test_plan_code_[^\n]+\n(?:\t[^\n]*\n)+",
                       lambda m: m[0] if m[0].startswith(keep) else "",source)
        assert focused.count(keep)==1
        # Avoid recompiling unrelated vector literals under the sanitizers.
        for name in results["vectors"]:
            ident="PLAN_CODE_"+name.upper()
            if focused.count(ident)==1:
                focused=re.sub(r"(?m)^const "+ident+r":.*$","",focused)
        focused=focused.replace('from "patch.lsrk" import PlanCodePatch',join("patch"))
        path=f"mut{i}.lsrk"
        (work/path).write_text(focused.replace(old,new))
        try:
            run(2,laser,"test",path,fail=f"FAIL test_plan_code_{case}:",log=f"mut{i}.log")
        except RuntimeError:
            failures.append(line)
        results["rungs"]["2"][-1]["mutation"]=line
    assert not failures,failures
    results["mutations_rejected"]=len((oracle/"mutations.tsv").read_text().splitlines())

try:
    main()
finally:
    if not sys.argv[1:]:
        receipt=json.dumps(results,indent=2)+"\n"
        (work/"evidence.json").write_text(receipt)
        # The aggregate runner requests a receipt by removing it in its private copy.
        if not (src/"evidence.json").exists() and os.access(src,os.W_OK):
            with (src/"evidence.json").open("x") as f:
                f.write(receipt)
