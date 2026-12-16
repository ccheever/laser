"""Compile the walker storage session apart from the compact engine ABI."""
import json
import os
import re
from pathlib import Path

from assemble import here, scratch
from groups import fragment

shared = ["shared/"+name+".lsrk" for name in (
    "paint_state","visitor","columns","breaks","prepared_refs","safety","shape_wait","item_rows","mapped_sources")]


def source(support, root):
    paths = [here/p for p in support+shared] + [root/name for name in (root/"join.txt").read_text().split()]
    unit = "\n".join(fragment(path) for path in paths)
    return re.sub(r"^@export_abi\n", "", unit, flags=re.M).replace("pub fn ", "fn ")+"\n"+fragment(root/"owner.lsrk")


def build(run, support, root=here/"walk"):
    (scratch/"te_walk.lsrk").write_text(source(support,root))
    result=json.loads(run(os.environ["LASER"],"build","te_walk.lsrk","--owner","TeWalkOwner",
        "--lean","--release","--emit-abi","te_walk","--static-lib","libte_walk.a","--json"))
    assert result["verification_mode"]=="lean4"
    return result["lean_ir"]


def link(run, binding="te_walk/te_walk.rs", archive="te_walk", output="libte_walk.rlib"):
    run("rustc","--crate-type=rlib","--crate-name","te_walk","--edition=2021","-O",
        "-L","native=.","-l","static="+archive,binding,"-o",output)
