"""Build the integration closure in plan order without reading any Rust sources."""
from pathlib import Path
import sys
sys.path.insert(0,"oracle")
from check import build, run, laser
from join import library

def native():
    names="rotation convex mesh geometry bodies broad terrain".split()
    # Use the existing physics-core provider through its constructor.
    # The lead's dependency selection only reads top-level core files.
    source=Path("vendor/game/physics/core/query/geometry.lsrk").read_text()
    constructors=source[:source.index("fn pc_has(")]
    import re
    dependencies=set(re.findall(r"\b(pc_\w+)\(",constructors))-set(re.findall(r"fn (pc_\w+)\(",constructors))
    extra=" ".join(name+"(" for name in sorted(dependencies))
    from specialize import specialize
    packet=Path("geometry/retained/packet.lsrk").read_text()
    code="\n".join((library(groups=names,extra=extra),constructors,specialize(constructors),packet))
    (build/"geometry.lsrk").write_text(code)
    run(laser,"build","geometry.lsrk","--release","--lean","--emit-abi","abi")
    run("clang","-std=c11","-O3","-ffp-contract=off","-c","abi/geometry.c","-o","group.o")
    run("ar","rcs","libgroup.a","group.o")
    run("rustc","--edition=2021","-O","--crate-type=rlib","--crate-name=group_bridge","abi/geometry.rs",
        "-L.","-lstatic=group","-o","libgroup_bridge.rlib")
if __name__=="__main__":
    native()
