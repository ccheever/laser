"""Build and test only in lane scratch. Save the executed commands and their results."""
import csv, hashlib, json, os, platform, re, shlex, shutil, subprocess, sys, tempfile
from pathlib import Path

env = os.environ
root = Path(env["LANE_ROOT"])
pins = Path(env["KPORT"])
laser = env["LASER"]
rust = root/"rust"
work = Path(tempfile.mkdtemp(dir=env["TMPDIR"],prefix="code."))
(work/"ar").symlink_to(shutil.which("llvm-ar"))
env["PATH"]=str(work)+":"+env["PATH"]
print(work,flush=True)
oracle = Path(__file__).resolve().parent
src = oracle.parent
release = Path(env["CARGO_TARGET_DIR"])/"release"
results = dict(host=platform.platform(), ok=False, rungs={"1":[],"2":[],"3":[]})
for pin in ("compiler","exact3"):
    results[pin+"_pin"]=(pins/(pin+"-pin")).read_text().strip()

def run(rung,*cmd,cwd=work,fail=None,log=None):
    command=shlex.join(list(map(str,cmd))).replace(str(work),"$WORK").replace(str(root),"$LANE_ROOT")
    print(command[:170],flush=True)
    row=dict(command=command,cwd=str(cwd).replace(str(work),"$WORK").replace(str(root),"$LANE_ROOT"))
    if rung:
        results["rungs"][str(rung)].append(row)
    proc=subprocess.run(cmd,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    s=proc.stdout
    if log: (work/log).write_text(s)
    row["exit"]=proc.returncode
    if fail and proc.returncode and fail in s:
        row["rejected"]=fail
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

def rustc(name,*args):
    deps=sorted(set(p.parent for p in release.rglob("*.rlib")))
    run(2,env["PLAN_RUSTC"],"--edition=2021","-Copt-level=3","-Cpanic=abort","-Ccodegen-units=1","-Clto=thin",
        oracle/(name+".rs"),"--extern","exact_plan="+str(release/"libexact_plan.rlib"),
        *["-Ldependency="+str(d) for d in deps],*args,"-o",name)

def embed(key,data):
    return 'const PLAN_CODE_'+key.upper()+': Slice[u8]=b"'+''.join('\\x%02x'%x for x in data)+'"\n'

def join(*files):
    return '\n'.join((src/(name+".lsrk")).read_text() for name in files)

def build(name,code):
    path=name+".lsrk"
    (work/path).write_text(code)
    run(1,laser,"verify",path,"--target=native64","--lean","--json",log=name+".json")
    run(1,laser,"build",path,"--target=native64","--release","--lean","--emit-abi",name+"abi","--static-lib","lib"+name+".a")

def generate():
    from schema import projection
    (work/"schema.bin").write_bytes(projection(rust/"plan/tables/format.json"))
    shared=join("../types","../entry","../reader")
    build("gen",shared+join("generate"))
    env["PLAN_SCHEMA"]=str(work/"genabi/gen.rs")
    run(1,env["PLAN_RUSTC"],"--edition=2021",oracle/"schema.rs","-L.","-lstatic=gen","-o","schema")
    run(1,"./schema")
    return shared+embed("layout",(work/"layout.bin").read_bytes())

def main():
    run(2,"cargo","build","--offline","--locked","--release","-p","exact-plan",cwd=rust)
    shared=generate()
    fixture=(rust/"plan/tests/format.rs").read_text().split("#[test]")[0]
    (work/"fixtures.rs").write_text(fixture[fixture.index("use exact_plan"):])
    env["PLAN_FIXTURES"]=str(work/"fixtures.rs")
    env["STDLIB_INDEX"]=str(sorted([*json.loads((rust/"plan/tables/format.json").read_bytes())["enums"],"Stdlib"]).index("Stdlib"))
    rustc("vectors")
    run(2,"./vectors")
    code=shared+join("../writer","bytecode","decode","check_code","asm")
    build("code",code)
    tests=code+join("generate")
    results["vectors"]={}
    for f in sorted(work.glob("*.bin")):
        data=f.read_bytes()
        results["vectors"][f.stem]=dict(bytes=len(data),sha256=hashlib.sha256(data).hexdigest())
        if f.stem!="layout": tests+=embed(f.stem,data)
    tests+=join("oracle/replay")
    (work/"test.lsrk").write_text(tests)
    run(2,laser,"test","test.lsrk","--json",log="tests.json")
    for line in (oracle/"mutations.tsv").read_text().splitlines():
        case,old,new=line.split("\t")
        assert tests.count(old)==1,old
        focused=re.sub(r"pub fn test_plan_code_(?!"+case+r"\()", "fn plan_code_unused_", tests)
        (work/"mut.lsrk").write_text(focused.replace(old,new))
        run(2,laser,"test","mut.lsrk",fail=f"FAIL test_plan_code_{case}:")
        results["rungs"]["2"][-1]["mutation"]=line
    results["files"]={"plan/src/bytecode.rs":2,"plan/build/check_code.rs":2,"plan/src/asm.rs":2}
    results["ok"]=True

try:
    main()
finally:
    (src/"evidence.json").write_text(json.dumps(results,indent=2)+"\n")
