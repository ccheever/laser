"""Differential, portable and overlay checks. No changes to RUST_TREE."""
from pathlib import Path
import os,sys,shutil,subprocess,json,platform,hashlib,re,runpy
import audit,fixture,probe,seeds,launch
from replay import work,run,library,replay,cases,commands,production

def compile_rust(name):
    run("rustc","-Awarnings","--edition=2021","-O",name+".rs","-L",".","-lstatic=ordering","-o",name)

def standalone():
    import integration
    shutil.copyfile(integration.rust/integration.module,work/"order_file.rs")
    shutil.copyfile("oracle/adapter/constants.rs",work/"emit.rs")
    compile_rust("emit")
    (work/"constants.rs").write_text(run("./emit"))
    (work/"adapter.rs").write_bytes(integration.adapter())
    shutil.copyfile("oracle/standalone.rs",work/"standalone.rs")
    run("rustc","--edition=2021","--test","standalone.rs","-L",".","-lstatic=ordering","-o","suite")
    log=run("./suite","--test-threads=1",log="standalone.log")
    assert "8 passed; 0 failed" in log
    shutil.copyfile("oracle/generated.rs",work/"generated.rs")
    compile_rust("generated")
    generated=json.loads(run("./generated",log="gen.log"))
    assert min(generated["map"],generated["parse"])>=1_000_000
    shutil.copyfile("oracle/adapter/pure.rs",work/"pure.rs")
    shutil.copyfile("oracle/scale.rs",work/"scale.rs")
    compile_rust("scale")
    generated["scale"]=json.loads(run("./scale",log="scale.log"))
    generated["header_mutant_failures"]=audit.header()
    bypass=probe.probe(work)
    return generated,bypass

def bench():
    shutil.copyfile(Path(os.environ["RUST_TREE"])/"apple/tool/src/build/order_file.rs",work/"order_file.rs")
    shutil.copyfile("oracle/adapter/pure.rs",work/"pure.rs")
    shutil.copyfile("oracle/bench.rs",work/"bench.rs")
    compile_rust("bench")
    print(run(sys.executable,"-B",Path("oracle/bench.py").resolve(),log="bench.json"),end="")

def harvest():
    import integration
    tree=integration.tree
    source=integration.rust
    marker=work/".ordering-copy"
    if tree.exists():
        if not marker.exists() or source==tree or tree in source.parents:
            raise ValueError("use dedicated ordering scratch")
        shutil.rmtree(tree)
    marker.touch()
    def ignore(directory,names):
        if Path(directory)==source:
            return {".git","target"}|{p for p in names if (source/p) in work.parents}
        return set()
    shutil.copytree(source,tree,symlinks=True,ignore=ignore)
    run("git","init","-q",cwd=tree)
    runpy.run_path("oracle/prepare.py")
    for name,target in [("ordering_ref","vectors"),("ordering_cases","fixtures")]:
        actual=run("cargo","run","--offline","--locked","-p","exact-apple-tool","--example",name,cwd=tree,log=name+".log")
        (work/(name+".actual")).write_text(actual)
        if actual!=Path("oracle/"+target+".lsrk").read_text(): raise ValueError(name+" vector mismatch")
    observed=launch.harvest(tree)
    graph=fixture.graphs(tree)
    (work/"graphs.lsrk").write_text(graph)
    return graph,observed

def report(build,base,debug,generated,bypass,main,extras,faults,tests,negative,control,observed):
    binding=(work/"abi/ordering.rs").read_text().splitlines()[0]
    if os.environ["K_PIN"][:12] not in binding:
        raise ValueError("ordering ABI does not match K_PIN")
    observed["source_sha256"]=hashlib.sha256((fixture.sources()+Path("oracle/observe.lsrk").read_text()).encode()).hexdigest()
    observed["vectors_sha256"]=hashlib.sha256(Path("oracle/launch_cases.lsrk").read_bytes()).hexdigest()
    observed["mutation_command"]="kmutate oracle/<unit>.lsrk --root . --max 4 --jobs 1 --seed 1 --out $WORK/launch-<unit>.tsv --run 'python3 -B oracle/launch_mutations.py'"
    evidence=dict(exact3_pin=os.environ["EXACT3_PIN"],compiler_pin=os.environ["K_PIN"],
        rustc=run("rustc","--version").strip(),host=platform.platform(),
        source_sha256=hashlib.sha256(production().encode()).hexdigest(),
        compiler_sha256=hashlib.sha256(Path(os.environ["LASER"]).read_bytes()).hexdigest(),
        rung1=build,base=base,
        rung2=dict(launch=observed,ordering=main,fixtures=extras,generated=generated,bypass_refused=bypass,
            debug_transitions=debug,kmutate=faults,fixture_seeds=negative,
            fixture_seed_failures=sum(x["failed"] for x in negative),
            standalone_passed=int(re.search(r"(\d+) passed;",(work/"standalone.log").read_text())[1]),
            commands=[
                "rustc --edition=2021 --test standalone.rs -L . -lstatic=ordering -o suite && ./suite --test-threads=1",
                "cargo run --offline --locked -p exact-apple-tool --example ordering_ref",
                "cargo run --offline --locked -p exact-apple-tool --example ordering_cases",
                "cargo tree --offline --locked -p exact-apple-session -e normal --target <rustc host> (both fixture flag sets)",
                "rustc -O --edition=2021 generated.rs -L . -lstatic=ordering -o generated && ./generated",
                "rustc -O --edition=2021 scale.rs -L . -lstatic=ordering -o scale && ./scale",
                "laser test m11.lsrk --json --pilot-fuel 50000000 (expect header failures)",
                "oracle/probe.py probe(work)","oracle/audit.py survey() verifies retained sweep digests"]),
        rung3=dict(claimed=False,tests=tests,reference_control=control,exclusion="lib_tests.rs termination case targets PID 1"),
        scaffold_lines={str(p):len(p.read_bytes().splitlines()) for p in sorted(Path("oracle").rglob("*.rs"))})
    data=json.dumps(evidence,indent=2)+"\n"
    (work/"evidence.json").write_text(data)
    if tests is None:
        print("Rungs 1 and 2 passed",flush=True)
        return
    Path(os.getenv("ORDER_EVIDENCE","evidence.json")).write_text(data)
    if len(tests)!=4 or any(t["status"] or not t["passed"] for t in tests): sys.exit(1)
    if tests[0]["passed"]!=8 or tests[1]["passed"]!=4: sys.exit("missing assigned tests")

def main():
    mode=sys.argv[1:]
    if mode not in ([],["bench"],["build"],["differential"]): sys.exit("usage: ./check.sh [build|bench|differential]")
    build=library()
    if mode==["bench"]: return bench()
    basic=replay("cases",cases())
    if mode==["build"]:
        replay("fixture_vectors",fixture.assemble(work))
        return
    import integration
    base=audit.base()
    debug=audit.debug()
    generated,bypass=standalone()
    graph,observed=harvest()
    fixture_body=fixture.assemble(work)+graph
    extras=replay("fixtures",fixture_body)
    negative=seeds.refuse(fixture_body)
    tests=None if mode==["differential"] else integration.integrate()
    control=integration.reference_control(tests[-1]) if tests else None
    faults,observed["kmutate"]=audit.survey()
    report(build,base,debug,generated,bypass,basic,extras,faults,tests,negative,control,observed)

if __name__=="__main__": main()
