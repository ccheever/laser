"""Join with the landed checks group, then install both Rust projections."""
import os
from pathlib import Path
import sys
import runpy
import shutil
import re
sys.path.insert(0,str(Path("../oracle").resolve()))
from combined import assemble


def link(run,laser,work):
    dest=work/"linked"
    dest.mkdir()
    group=Path.cwd()
    try:
        os.chdir("..")
        assemble(["checks","driver"],dest,{})
    finally:
        os.chdir(group)
    source=dest/"session.lsrk"
    # checks already imports the Contract debug formatter from cs.lsrk.
    with source.open("a") as f:
        f.write("""
pub fn ses_driver_quote(text: Slice[u8], edit dst: Slice[u8]) -> u32:
	return ses_debug_word(text:,edit dst:)
""")
    run(laser,"build",source,"--release","--lean","--emit-abi",dest,"--static-lib",dest/"libsession.a")
    return dest


def install(tree,dest):
    group=Path.cwd()
    try:
        os.chdir("../checks")
        runpy.run_path("oracle/adapter/install.py")["install"](tree,dest)
    finally:
        os.chdir(group)
    folder=tree/"session/src"
    driver=folder/"test_driver.rs"
    driver.write_text(Path("oracle/adapter/driver.rs").read_text())
