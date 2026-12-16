"""A skipped call returns the default scalar. A substitute returns a different size."""
import os
from pathlib import Path
import re
import shutil
import signal
import subprocess


def compare(run,dest,target,count):
    tree=target/"session_commands_reference"
    examples=tree/"session/examples"
    private=examples/"private"
    shutil.copyfile("oracle/adapter/close.rs",private/"adapter.rs")
    shutil.copyfile("oracle/vectors.jsonl",private/"vectors.jsonl")
    shutil.copyfile("oracle/compare.rs",examples/"ses_commands_linked.rs")
    shutil.copyfile("oracle/adapter/clock.rs",private/"clock_adapter.rs")
    shutil.copyfile("oracle/clock.jsonl",private/"clock.jsonl")
    shutil.copyfile("oracle/adapter/settlement.rs",private/"settlement_adapter.rs")
    shutil.copyfile("oracle/settlement.jsonl",private/"settlement.jsonl")
    shutil.copyfile("oracle/refusal.jsonl",private/"refusal.jsonl")
    traces(private)
    host_traces(private)
    code=(dest/"commands.rs").read_text()
    entries=[]
    def inject(match):
        entry=match[1]
        entries.append(entry)
        body=match[0]
        assert body.count("    Ok(out_ret)")==1
        default,replacement=("false","!out_ret") if entry=="ses_cli_clock_time" else ("0","out_ret ^ 1")
        if entry in ("ses_cli_settled_at","ses_cli_released","ses_cli_turn_refusal","ses_cli_settle","ses_cli_step","ses_cli_step_fields"):
            default,replacement="-1","-2"
        body=body.replace("    let mut out_ret",f'    if crate::fault("skip:{entry}") {{ return Ok({default}); }}\n    let mut out_ret')
        return body.replace("    Ok(out_ret)",f'    if crate::fault("replace:{entry}") {{ return Ok({replacement}); }}\n    Ok(out_ret)')
    bindings=re.sub(r"^pub fn (ses_cli_\w+)\(.*?^}",inject,code,flags=re.M|re.S)
    assert len(entries)==code.count("pub fn ses_cli_")>0
    (private/"bindings.rs").write_text(bindings)
    with (examples/"ses_commands_linked.rs").open("a") as out:
        out.write('\nfn fault(name:&str)->bool { std::env::args().nth(1).as_deref()==Some(name) }\n')
    run("cargo","rustc","--offline","--locked","--release","-p","exact-session",
        "--example","ses_commands_linked","--","-L",dest,"-l","static=commands",cwd=tree)
    binary=target/"release/examples/ses_commands_linked"
    assert run(binary).strip()==f"{count} matched"
    rejected=[]
    for name in entries:
        for kind in ("skip","replace"):
            fault=f"{kind}:{name}"
            p=subprocess.run([binary,fault],text=True,capture_output=True)
            site="private/adapter.rs" if fault=="replace:ses_cli_not_saved" else "ses_commands_linked.rs"
            if name=="ses_cli_clock_time":
                site="private/clock_adapter.rs"
            expected="assertion `left == right` failed"
            if name in ("ses_cli_settled_at","ses_cli_released"):
                site="private/settlement_adapter.rs"
                if name=="ses_cli_released":
                    expected="assertion failed: len > 0"
            if name=="ses_cli_refused":
                site="private/adapter.rs"
                if kind=="skip":
                    expected="assertion failed: size > 0"
            if name in ("ses_cli_settle","ses_cli_turn_refusal"):
                site="private/engine_adapter.rs"
                if name=="ses_cli_turn_refusal":
                    expected="assertion failed: n > 0"
            if name in ("ses_cli_step","ses_cli_step_fields"):
                site="private/step_adapter.rs"
                if name=="ses_cli_step_fields":
                    expected="assertion failed: n > 0"
            assert (p.returncode==-signal.SIGABRT and f"panicked at session/examples/{site}:" in p.stderr
                    and expected in p.stderr),(fault,p.stderr)
            rejected.append(fault)
    return dict(adapter_vectors=count,adapter_faults=rejected)


def traces(private):
    """Drive the same fresh scripted Client twice and compare every request."""
    src=Path("oracle/engine.rs").read_text().replace('include!("private/','include!("')
    src=src.replace("struct Client {","#[derive(Clone)]\nstruct Client {")
    src=src.replace("let answer = match settle","let candidate=c.clone();\n    let answer = match settle")
    line='    println!("{}", json!([inputs, c.trace.into_inner(), answer]));'
    assert src.count(line)==1
    src=src.replace(line,'''    let observed=match super::engine::settle(from,delivery,|op|candidate.call(op),||candidate.checkpoint()) {
        Ok((result,text))=>json!([result,text]),
        Err(d)=>json!([d]),
    };
    assert_eq!(candidate.trace.into_inner(),c.trace.into_inner());
    assert_eq!(observed,answer,"{inputs}");
    COUNT.fetch_add(1,std::sync::atomic::Ordering::Relaxed);''')
    src+='''
static COUNT:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
pub fn check()->usize {
    main();
    COUNT.load(std::sync::atomic::Ordering::Relaxed)
}
'''
    (private/"trace.rs").write_text(src)
    shutil.copyfile("oracle/adapter/engine.rs",private/"engine_adapter.rs")


def host_traces(private):
    """Match real command results with the same serialized host responses."""
    src=Path("oracle/step.rs").read_text().replace('include!("private/','include!("')
    src=src.replace("let answer = match step","let candidate=c.clone();\n    let answer = match step")
    line='    println!("{}", json!([inputs, c.trace.into_inner(), answer]));'
    assert src.count(line)==1
    src=src.replace(line,'''    let record=serde_json::from_value(candidate.expected.clone()).unwrap();
    let observed=match super::host::step(HOST,record,|r|on(&candidate,HOST,r),||candidate.checkpoint()) {
        Ok((result,text))=>json!([result,text]),
        Err(d)=>json!([d]),
    };
    assert_eq!(candidate.trace.into_inner(),c.trace.into_inner());
    assert_eq!(observed,answer,"{inputs}");
    COUNT.fetch_add(1,std::sync::atomic::Ordering::Relaxed);''')
    src+='''
static COUNT:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
pub fn check()->usize {
    main();
    COUNT.load(std::sync::atomic::Ordering::Relaxed)
}
'''
    (private/"step_trace.rs").write_text(src)
    shutil.copyfile("oracle/adapter/step.rs",private/"step_adapter.rs")
