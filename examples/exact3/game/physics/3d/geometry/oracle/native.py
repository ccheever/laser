"""Build the integration closure in plan order without reading any Rust sources."""
from pathlib import Path
import sys
sys.path.insert(0,"oracle")
from check import build, run, laser
from join import library

def native():
    names="rotation convex mesh geometry bodies broad terrain".split()
    (build/"geometry.lsrk").write_text(library(groups=names))
    run(laser,"build","geometry.lsrk","--release","--lean","--emit-abi","abi")
    run("clang","-std=c11","-O3","-ffp-contract=off","-c","abi/geometry.c","-o","group.o")
    run("ar","rcs","libgroup.a","group.o")
    run("rustc","--edition=2021","-O","--crate-type=rlib","--crate-name=group_bridge","abi/geometry.rs",
        "-L.","-lstatic=group","-o","libgroup_bridge.rlib")
if __name__=="__main__":
    native()
