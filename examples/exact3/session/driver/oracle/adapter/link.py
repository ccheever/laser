"""Join the landed checks and launch providers in one session archive."""
import os
from pathlib import Path
import sys
import runpy
import shutil
import re
sys.path.insert(0,str(Path("../oracle").resolve()))
from combined import assemble
sys.path.insert(0,str(Path("oracle").resolve()))
from projection import project


def link(run,laser,work):
    dest=work/"linked"
    dest.mkdir()
    group=Path.cwd()
    try:
        graph=work/"graph"
        graph.mkdir()
        os.chdir(project(graph))
        assemble(["checks","launch","driver"],dest,{})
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
    # Use launch's projection with the single archive already installed
    # by checks. No second copy of the shared request/response records.
    try:
        os.chdir("../launch")
        part=Path("oracle/adapter")
        splice=runpy.run_path(str(part/"install.py"))["splice"]
        import importlib.util
        spec=importlib.util.spec_from_file_location("driver_launch",part/"overlay.py",submodule_search_locations=[str(part.resolve())])
        provider=importlib.util.module_from_spec(spec)
        sys.modules["driver_launch"]=provider
        spec.loader.exec_module(provider)
        overlay=provider.overlay
        lib=folder/"lib.rs"
        body=lib.read_text().replace("use api::{send","use ses_bindings as k;\nuse api::{send")
        body=splice(body,"pub fn after_close","/// The engine for an app directory, as",
                    (part/"after.rs").read_text())
        lib.write_text(overlay(body,splice))
        shutil.copyfile(part/"startup.rs",folder/"startup.rs")
    finally:
        os.chdir(group)
    driver=folder/"test_driver.rs"
    driver.write_text(Path("oracle/adapter/driver.rs").read_text())


def skips(run,dest):
    import json
    calls=set(re.findall(r'k::(ses_\w+)',Path("oracle/adapter/driver.rs").read_text()))
    answers=dict(line.split("\t") for line in Path("oracle/adapter/answers.tsv").read_text().splitlines())
    assert set(answers)==calls, sorted(set(answers)^calls)
    flow=dict(line.split("\t") for line in Path("oracle/adapter/flow.tsv").read_text().splitlines())
    assert set(flow)==calls
    entries=[]
    def inject(m):
        name=m[1]
        if name not in calls: return m[0]
        entries.append(name)
        slot=len(entries)
        return m[0][:m.start(3)-m.start()]+f"""
    use crate::Ordering::SeqCst;
    if crate::SKIP.load(SeqCst)=={slot} {{return Ok(Default::default())}}
    let observed=(|| -> Result<{m[2]},LaserError> {{
        {m[3]}
    }})();
    if crate::FLOW.compare_exchange({slot},0,SeqCst,SeqCst).is_ok() {{
        crate::REACHED.store({slot},SeqCst);
        return observed.map(|value| {{let _=&value; {flow[name]}}});
    }}
    let actual=if crate::CHALLENGE.load(SeqCst)=={slot} {{
        assert!(observed.is_ok());
        crate::REACHED.store({slot},SeqCst);
        Ok(Default::default())
    }} else {{observed}};
    if crate::REPLACE.load(SeqCst)=={slot} {{return actual.map(|_| {answers[name]})}}
    actual
}}"""
    code=re.sub(r"^pub fn (ses_\w+)\([^\n]*?\) -> Result<(\w+), LaserError> \{(.*?)^\}",inject,
                (dest/"session.rs").read_text(),flags=re.M|re.S)
    assert set(entries)==calls and calls
    (dest/"probes.rs").write_text(code+f"\npub const ENTRIES:&[&str]=&{json.dumps(entries)};\n")
    shutil.copyfile("oracle/adapter/probe.rs",dest/"probe.rs")
    run("rustc","--edition=2021","-O","probe.rs","-Lnative=.","-lstatic=session",cwd=dest)
    controls={}
    for mode in ("direct","skipped","substituted"):
        result=run(dest/"probe",mode,check=False)
        assert result.returncode==(0 if mode=="direct" else 1), (mode,result.stderr)
        names=result.stdout.splitlines()
        assert entries==names,(mode,sorted(set(entries)-set(names)))
        controls[mode]=names
    shutil.copyfile("oracle/adapter/host.rs",dest/"host.rs")
    (dest/"driver.rs").write_text(Path("oracle/adapter/driver.rs").read_text()+"\n"+Path("oracle/adapter/flow.rs").read_text())
    run("rustc","--edition=2021","-O","host.rs","-Lnative=.","-lstatic=session",cwd=dest)
    effects=run(dest/"host",cwd=dest).stdout.splitlines()
    assert effects==entries
    controls["effects"]=effects
    return controls
