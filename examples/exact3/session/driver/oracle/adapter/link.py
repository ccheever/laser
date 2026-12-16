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


def skips(run,dest):
    import json
    calls=set(re.findall(r'k::(ses_\w+)',Path("oracle/adapter/driver.rs").read_text()))
    entries=[]
    def inject(m):
        name=m[1]
        if name not in calls: return m[0]
        entries.append(name)
        value={"SesRequest":"SesRequest{session:0,epoch:0,serial:0,op:0,resource:0,payload:0,capacity:0}",
               "SesTestResult":"SesTestResult{assertions:0,failures:0,hits:0,carrier_asks:0}"}.get(m[2],"Default::default()")
        return m[0]+f'\nif crate::SKIP.load(crate::Ordering::SeqCst)=={len(entries)} {{ return Ok({value}); }}'
    code=re.sub(r"^pub fn (ses_\w+)\(.*?\) -> Result<(\w+), LaserError> \{",inject,
                (dest/"session.rs").read_text(),flags=re.M)
    assert set(entries)==calls and calls
    (dest/"probes.rs").write_text(code+f"\npub const ENTRIES:&[&str]=&{json.dumps(entries)};\n")
    shutil.copyfile("oracle/adapter/probe.rs",dest/"probe.rs")
    run("rustc","--edition=2021","-O","probe.rs","-Lnative=.","-lstatic=session",cwd=dest)
    refused=run(dest/"probe").stdout.splitlines()
    assert refused==entries
    return refused
