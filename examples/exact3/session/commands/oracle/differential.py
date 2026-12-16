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
    code=(dest/"commands.rs").read_text()
    entries=[]
    def inject(match):
        entry=match[1]
        entries.append(entry)
        body=match[0]
        assert body.count("    Ok(out_ret)")==1
        default,replacement=("false","!out_ret") if entry=="ses_cli_clock_time" else ("0","out_ret ^ 1")
        if entry in ("ses_cli_settled_at","ses_cli_released"):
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
            assert (p.returncode==-signal.SIGABRT and f"panicked at session/examples/{site}:" in p.stderr
                    and expected in p.stderr),(fault,p.stderr)
            rejected.append(fault)
    return dict(adapter_vectors=count,adapter_faults=rejected)
