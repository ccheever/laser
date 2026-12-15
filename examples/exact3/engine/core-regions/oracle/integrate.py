import os
import re
from pathlib import Path
from adapter.overlay import apply

def integrate(run, section, abi, ws, work):
    # Bundle the archive into the generated binding crate.
    binding=abi/"libregions_k.rlib"
    run("rustc","--edition=2021","--crate-name","regions_k","--crate-type","rlib",
        abi/"regions.rs","-L",abi,"-lstatic=regions","-o",binding,cwd=ws)
    os.environ.update(REGIONS_RLIB=str(binding),
                      REGIONS_BINDING=str(abi/"regions.rs"),
                      RUSTC_WORKSPACE_WRAPPER=str(Path("oracle/adapter/compiler.py").resolve()))
    os.environ["RUSTDOCFLAGS"]="-Ldependency="+str(abi)
    for file in ("vectors.rs","bench.rs"):
        (ws/"engine/core-regions/examples"/file).unlink(missing_ok=True)
    apply(ws/"engine/core-regions/src")
    for pkg in ["exact-core-regions","exact-core-products","exact-core-plan"]:
        args=["cargo","test","--offline","--locked","-p",pkg]
        if pkg=="exact-core-plan":
            args+=["--lib"]
        result=run(*args,cwd=ws)
        (work/(pkg+".log")).write_text(result)
        passed=sum(int(n) for n in re.findall(r"test result: ok. (\d+) passed",result))
        assert passed>0
        section[pkg]=passed
