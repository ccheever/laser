"""Run compiled early-return controls in a separate adapter build.

Select one faulty entry per fresh process. The ordinary test binary must pass
and the altered binary must fail in the specific case that uses the entry.
The generated Rust bindings only exist in scratch.
"""
from pathlib import Path
import json
import os
import re
import shutil
from run import commands
from run import scratch

folder = Path(__file__).parent

def controls(run, staged):
    from runtime_calls import verify
    entries=set((folder/"native.txt").read_text().split())
    entries.update(["te_edit_cache_balance","te_edit_cache_policy"])
    # Every public owner operation in these bindings is used by this adapter.
    # Check the manifest against the generated API as well as actual returns.
    exported=set()
    seen=set()
    dest=scratch/"controls"
    dest.mkdir(exist_ok=True)
    trace=dest/"witness"
    if trace.exists(): shutil.rmtree(trace)
    trace.mkdir()
    for name in ["engine","te_edit_cache","te_edit_source","te_edit_profile"]:
        path=scratch/("native" if name=="engine" else name)/(name+".rs")
        def intercept(m):
            entry=m[2] if name=="engine" else name+"_"+m[2]
            if name!="engine" or entry in entries: exported.add(entry)
            if entry not in entries: return m[0]
            assert entry not in seen
            seen.add(entry)
            error="LaserError::BoundsTrap" if name=="engine" else "Error::Bounds"
            return m[1]+f"""
        static CHECK: std::sync::OnceLock<String>=std::sync::OnceLock::new();
        let mode=CHECK.get_or_init(||{{
            if let Ok(dir)=std::env::var("TE_EVENTS"){{
                std::fs::write(std::path::Path::new(&dir).join("{entry}"),std::thread::current().name().unwrap()).unwrap();
            }}
            std::env::var("TE_BYPASS").unwrap_or_default()
        }});
        if mode=="skip:{entry}" {{eprintln!("fault {{mode}}");return Err({error});}}
""" + m[3] + f"""
        if mode=="replace:{entry}" {{eprintln!("fault {{mode}}");return Err({error});}}
"""
        pattern=(r'(?ms)(^pub fn (te_edit_\w+)\([^\n]*? -> Result<[^\n]*?\{\n)(.*?LaserError::from_status\(st\)\?;)'
                 if name=="engine" else r'(?ms)(^    pub fn r#(\w+)\([^\n]*? -> Result<[^\n]*?\{\n)(.*?^        status\(.*?\)\?;)')
        fault=re.sub(pattern,intercept,path.read_text())
        (dest/(name+".rs")).write_text(fault)
        lib=name+"_k" if name=="engine" else name
        run("rustc","--crate-type=rlib","--crate-name",lib,"--edition=2021",
            "-L","native=..","-l","static="+name,name+".rs","-o","lib"+lib+".rlib",cwd=dest)
    assert seen==entries,entries-seen
    assert exported==entries,exported^entries
    flags=f"--extern engine_k={dest}/libengine_k.rlib -L native={scratch} -L dependency={dest}"
    env=dict(os.environ,RUSTFLAGS=flags,RUSTDOCFLAGS=flags)
    build=staged/"text/engine/build.rs"
    old=build.read_bytes()
    example=staged/"text/balance/tests/edit_transactions.rs"
    example.write_bytes((folder/"transactions.rs").read_bytes())
    executables={}
    try:
        build.write_text('fn main(){println!("cargo:rustc-link-search=crate={}/controls",env!("TMPDIR"));}\n')
        for package,args in [("exact-text",["--lib","--test","inline_edits","--test","streaming_edits"]),
                             ("exact-text-balance",["--test","edit_transactions"])]:
            log=run("cargo","test","--locked","--offline","--no-run","--message-format=json",
                    "-p",package,*args,env=env,cwd=staged)
            for msg in map(json.loads,(line for line in log.splitlines() if line.startswith("{"))):
                if msg.get("executable"):
                    executables[msg["target"]["name"]]=msg["executable"]
    finally:
        build.write_bytes(old)
        example.unlink()
    witnesses={}
    for binary,case in [("exact_text","an_edit_that_cannot_fit_a_scalar"),
                        ("inline_edits","every_generated_inline_edit"),
                        ("streaming_edits",""), ("edit_transactions","transactions")]:
        directory=trace/binary
        directory.mkdir()
        log=run(executables[binary],case,"--test-threads=1","--nocapture",env=dict(env,TE_EVENTS=str(directory)))
        assert "test result: ok." in log and "ok. 0 passed" not in log
        for event in directory.iterdir():
            witnesses.setdefault(event.name,(binary,event.read_text()))
    assert set(witnesses)==entries,entries^set(witnesses)
    # Stock has no owner functions. Its corresponding answer is the public
    # transaction or test result, not a private handle. Select that binary
    # as a successful fallback for each entry, and apply the same return gate.
    stock=scratch/"stock"
    stock_test=stock/"text/balance/tests/edit_transactions.rs"
    stock_test.write_bytes((folder/"transactions.rs").read_bytes())
    original={}
    try:
        for package,args in [("exact-text",["--lib","--test","inline_edits","--test","streaming_edits"]),
                             ("exact-text-balance",["--test","edit_transactions"])]:
            log=run("cargo","test","--locked","--offline","--no-run","--message-format=json",
                    "-p",package,*args,env=dict(os.environ),cwd=stock)
            for msg in map(json.loads,(line for line in log.splitlines() if line.startswith("{"))):
                if msg.get("executable"):
                    original[msg["target"]["name"]]=msg["executable"]
    finally:
        stock_test.unlink()
    fallback={}
    for binary,case in sorted(set(witnesses.values())):
        dest=trace/("stock_"+binary+"_"+str(len(fallback)))
        dest.mkdir()
        result=run(original[binary],case,"--exact","--nocapture",env=dict(os.environ,TE_EVENTS=str(dest)))
        assert "test result: ok. 1 passed" in result and case in result
        observed={p.name for p in dest.iterdir()}
        for entry,call in witnesses.items():
            if call!=(binary,case):continue
            verify({entry},{p.name for p in (trace/binary).iterdir()})
            try:
                verify({entry},observed)
            except RuntimeError as err:
                assert entry in str(err)
                fallback[entry]=case
            else:
                raise AssertionError(entry)
    assert fallback.keys()==entries
    refused={"stock":fallback}
    for mode in ("skip","replace"):
        refused[mode]={}
        for entry in sorted(entries):
            binary,case=witnesses[entry]
            value=mode+":"+entry
            log=run(executables[binary],case,"--exact","--nocapture",env=dict(env,TE_BYPASS=value),failure=True)
            commands[-1]="TE_BYPASS="+value+" "+commands[-1]
            assert "fault "+value in log and "test result: FAILED" in log,(value,case,log[-600:])
            refused[mode][entry]=case
    return refused
