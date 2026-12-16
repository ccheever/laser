"""Install extra private oracle tests or replace both bodies in a scratch workspace."""
from pathlib import Path
import os
import re
import shutil
import subprocess
import owners
from bypass import instrument, stock_returns, publication_faults, trace_bindings
from bounded import run as bounded_run


def prepare(rust, dest, mode, abi=None):
    if not (dest/"Cargo.lock").exists():
        shutil.copytree(rust, dest, symlinks=True, ignore=shutil.ignore_patterns(".git","target","node_modules"))
    crate = Path("engine/core-plan")
    for rel in ["src/state/timers.rs", "src/live_time.rs", "src/lib.rs", "build.rs", "Cargo.toml",
                "src/state.rs", "src/state/mount.rs", "src/state/settlement.rs", "src/state/data.rs"]:
        original = (rust/crate/rel).read_text()
        body = original
        if mode == "oracle":
            tests = {"src/state/timers.rs": ["frames", "timer_cases", "steps", "keys"], "src/live_time.rs": ["live", "stage", "generated"]}
            if rel=="src/state/timers.rs":
                body+="\ntype TimerActionError = ActionError;\n"
                body+=Path("../session/oracle/adapter/timer_wire.rs").read_text()
                # Run the session's entire trap corpus against both the clock
                # ABI and the pinned Rust Debug formatter.
                corpus=Path("../session/oracle/timer_reference.rs").read_text()
                body+="\n#[test]\nfn cp_clock_diagnostics() {\n"
                body+=corpus.split("pub fn faults() {",1)[1].split("    for error in std::iter::once",1)[0]
                body+=Path("oracle/diagnostics.rs").read_text()+"\n}\n"
            for name in tests.get(rel, []):
                body += "\n" + Path("oracle", name+".rs").read_text()
        if mode in ("overlay","probe","oracle","discard"):
            if rel=="Cargo.toml":
                if mode=="oracle":
                    body=body.replace("[dev-dependencies]",'[dev-dependencies]\nlibm = "=0.2.16"')
            elif rel == "src/lib.rs":
                body += '\n#[allow(dead_code, unused_imports)] mod clock_abi { include!(concat!(env!("OUT_DIR"), "/clocks.rs")); }\n'
                if mode=="probe":
                    stock=(rust/crate/"src/live_time.rs").read_text().split("#[cfg(test)]\nmod tests")[0]
                    probes=Path("oracle/probe_live.rs").read_text().replace("cp_clock_probe_","cp_stock_probe_")
                    body+='\n#[cfg(test)] #[allow(dead_code)] mod clock_stock {\n'+stock+'\n'+probes+'\n}\n'
            elif rel == "build.rs":
                body = body.replace("fn main() {", '''fn main() {
    println!("cargo:rustc-link-search=native={}", env!("CLOCK_ABI"));
    println!("cargo:rustc-link-lib=static=clocks");
    println!("cargo:rerun-if-changed={}/libclocks.a", env!("CLOCK_ABI"));
    println!("cargo:rerun-if-changed={}/clocks.rs", env!("CLOCK_ABI"));
    std::fs::copy(concat!(env!("CLOCK_ABI"),"/clocks.rs"),std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("clocks.rs")).unwrap();''')
                if mode=="probe":
                    trace_bindings(abi)
                    body=body.replace('/clocks.rs','/probe.rs')
                if mode in ("probe","overlay"):
                    body=owners.link(body,abi,mode=="probe")
            elif mode in ("probe","overlay") and rel in ("src/live_time.rs", "src/state/timers.rs"):
                marker = "#[cfg(test)]\nmod tests"
                assert original.count(marker)==1
                body = Path("oracle/adapter",Path(rel).name).read_text()+"\n"+original[original.index(marker):]
        if mode in ("oracle","probe","discard") and rel in ("src/live_time.rs","src/state/timers.rs"):
            file=Path(rel).stem
            kind="timers" if file=="timers" else "live"
            body+="\n"+Path("oracle",f"probe_{kind}.rs").read_text()
            if mode=="discard":
                body=stock_returns(body,file)
        target = dest/crate/rel
        if target.read_text()!=body:
            target.write_text(body)
    if mode in ("probe","overlay"):
        owners.install(dest/crate)
        if mode=="probe":
            publication_faults(dest/crate)
            for rel in ["src/live_time.rs", "src/state/timers.rs"]:
                target=dest/crate/rel
                target.write_text(instrument(target.read_text(),target.stem))
    if abi:
        os.environ["CLOCK_ABI"]=str(abi.resolve())


def integrated(run, rust, dest, work):
    import hashlib
    failures=[]
    controls={}
    jobs=[(mode,pkg) for mode in ("stock","overlay") for pkg in ("exact-core-cost","exact-core-plan")]
    for mode,pkg in jobs:
        tree=work/"stock-tree" if mode=="stock" else dest
        prepare(rust,tree,mode,work/"abi")
        census=work/(mode+".tsv")
        env=dict(os.environ, EXACT_CORE_PLAN_CENSUS_OUTPUT=str(census))
        if mode=="stock":
            env["CARGO_TARGET_DIR"]=str(work/"stock-target")
        if pkg=="exact-core-plan":
            census.unlink(missing_ok=True)
        cmd=["cargo","test","--offline","--locked","--no-fail-fast","-p",pkg,"--","--test-threads=2"]
        log_path=work/f"{mode}-{pkg}.log"
        print(mode,*cmd,flush=True)
        with log_path.open("w") as stream:
            proc=bounded_run(cmd,cwd=tree,timeout=5400,env=env,stdout=stream,stderr=subprocess.STDOUT)
        log=log_path.read_text()
        counts=re.findall(r"^test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored;", log, re.M)
        passed,failed,ignored=[sum(int(x[i]) for x in counts) for i in range(3)]
        result=dict(command=" ".join(cmd),mode=mode,exit=proc.returncode,passed=passed,failed=failed,
                    ignored=ignored,failures=re.findall(r"^test (.*?) \.\.\. FAILED",log,re.M))
        if pkg=="exact-core-plan" and census.is_file():
            result["census_sha256"]=hashlib.sha256(census.read_bytes()).hexdigest()
        valid=bool(passed and failed==len(result["failures"]) and
                   proc.returncode==(101 if failed else 0) and
                   not re.search(r"^error(?:\[|: (?!test failed,|\d+ targets? failed:))",log,re.M) and
                   (pkg!="exact-core-plan" or "census_sha256" in result))
        result["complete"]=valid
        if mode=="stock":
            controls[pkg]=result
        else:
            base=controls[pkg]
            result["matches_stock"]=(valid and base["complete"] and
                sorted(result["failures"])==sorted(base["failures"]) and
                (passed,ignored)==(base["passed"],base["ignored"]) and
                (pkg!="exact-core-plan" or (work/"stock.tsv").read_bytes()==census.read_bytes()))
        if proc.returncode or not valid or not result.get("matches_stock",True):
            diagnostic=re.findall(r"^.*(?:census differs|panicked at|^error[:\[]|^test result: FAILED).*$",log,re.M)
            result["diagnostic"]="\n".join(diagnostic or log.splitlines()[-16:]).replace(str(dest),"$TREE").replace(str(work),"$BUILD")
            if not valid or not result.get("matches_stock",True):
                failures.append(mode+" "+pkg)
        run.append(result)
        print(result,flush=True)
    return failures
