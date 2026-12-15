import os
import re
from pathlib import Path
from adapter.overlay import apply
import runtime

def integrate(run, section, abi, ws, work):
    # Bundle the archive into the generated binding crate.
    observed,exports=runtime.instrument(abi)
    binding=abi/"libregions_k.rlib"
    run("rustc","--edition=2021","--crate-name","regions_k","--crate-type","rlib",
        observed,"-L",abi,"-lstatic=regions","-o",binding,cwd=ws)
    os.environ.update(REGIONS_RLIB=str(binding),
                      REGIONS_BINDING=str(abi/"regions.rs"),
                      RUSTC_WORKSPACE_WRAPPER=str(Path("oracle/adapter/compiler.py").resolve()))
    os.environ["CARGO_ENCODED_RUSTDOCFLAGS"]="\x1f".join(["-Ldependency="+str(abi),"--extern=regions_k="+str(binding)])
    for file in ("vectors.rs","bench.rs","generated.rs"):
        (ws/"engine/core-regions/examples"/file).unlink(missing_ok=True)
    apply(ws/"engine/core-regions/src")
    for pkg in ["exact-core-regions","exact-core-products","exact-core-plan"]:
        args=["cargo","test","--offline","--locked","-p",pkg]
        if pkg=="exact-core-plan":
            args+=["--lib"]
        hits=runtime.begin(ws,pkg)
        result=run(*args,cwd=ws)
        runtime.record(section,hits)
        (work/(pkg+".log")).write_text(result)
        passed=sum(int(n) for n in re.findall(r"test result: ok. (\d+) passed",result))
        assert passed>0
        section[pkg]=passed
    # Run the same harness against the adapter including named view messages.
    # Compare the full generated stream, not just the number of cases.
    import shutil
    examples=ws/"engine/core-regions/examples"
    source=ws.parent/"reference/engine/core-regions/examples"
    shutil.copyfile(source/"vectors.rs",examples/"vectors.rs")
    shutil.copytree(source/"harvest",examples/"harvest",dirs_exist_ok=True)
    import hashlib
    vector_id=hashlib.sha256((examples/"vectors.rs").read_bytes()).hexdigest()
    run("cargo","rustc","--offline","--locked","-p","exact-core-regions",
        "--features","app-modules","--example","vectors","--","--cfg","regions_decisions","--cfg","regions_adapter_"+vector_id,cwd=ws)
    hits=runtime.begin(ws,"app-modules")
    adapted=run(Path(os.environ["CARGO_TARGET_DIR"])/"debug/examples/vectors")
    (work/"adapted.lsrk").write_text(adapted)
    assert adapted==(work/"vectors.lsrk").read_text()
    section["adapter_oracle_comparisons"]=adapted.count("if ")
    runtime.record(section,hits)
    runtime.summarize(section,exports)
    runtime.challenge(section,ws,work)
