"""Omit every used generated call in turn and check the whole observed trace."""
import json
import os
from pathlib import Path
import re
import resource
import subprocess
from adapter.install import writer, publication


def compare(run,tree,target,dest):
    resource.setrlimit(resource.RLIMIT_CORE,(0,resource.getrlimit(resource.RLIMIT_CORE)[1]))
    examples=tree/"session/examples"
    body=writer((tree/"session/src/edit_stage.rs").read_text())
    (examples/"overlay.rs").write_text(body.replace("use ses_bindings as k;","use crate::ses_bindings as k;"))
    lines=Path('oracle/adapter/lines.rs').read_text()+Path('oracle/adapter/header.rs').read_text()
    (examples/'edit_projection.rs').write_text(lines)
    body+=lines
    calls=Path("oracle/adapter/calls.rs").read_text()
    calls+=Path("oracle/adapter/plan.rs").read_text()
    calls+="impl Compiled<'_> {\n"+Path("oracle/adapter/nodes.rs").read_text()+Path("oracle/adapter/code.rs").read_text()+"}\n"
    calls+=Path("oracle/adapter/domains.rs").read_text()
    calls+=Path("oracle/adapter/static_id.rs").read_text()
    calls+=Path("oracle/adapter/exclusion.rs").read_text()
    calls+=Path("oracle/adapter/style.rs").read_text()
    calls+=Path("oracle/adapter/literal.rs").read_text()
    calls+=Path("oracle/adapter/component_targets.rs").read_text()
    arg=Path("oracle/adapter/argument.rs").read_text()
    (examples/"arg_projection.rs").write_text(arg+'include!("syntax_image.rs");\ninclude!("edit_projection.rs");\ninclude!("arg_remove.rs");\ninclude!("proof_projection.rs");\n')
    body+=Path("oracle/adapter/value.rs").read_text()+Path("oracle/adapter/css.rs").read_text()
    body+=Path("oracle/adapter/apply.rs").read_text()
    body+=arg+Path("oracle/adapter/spelling.rs").read_text()
    (examples/"call_projection.rs").write_text(calls)
    failure=Path("oracle/adapter/failure.rs").read_text()
    (examples/"failure_projection.rs").write_text(failure)
    choice=Path("oracle/adapter/target.rs").read_text()
    (examples/"choice_projection.rs").write_text(choice)
    proof=Path("oracle/adapter/proof.rs").read_text()
    (examples/"proof_projection.rs").write_text(proof)
    publish=publication((tree/"session/src/edit.rs").read_text(),False)
    (examples/"publication_projection.rs").write_text(publish)
    body+=calls+failure+choice+proof+publish+Path("oracle/adapter/removal.rs").read_text()
    body+=Path("oracle/adapter/notice.rs").read_text()
    body+=Path("oracle/adapter/site_input.rs").read_text()
    body+=Path("oracle/adapter/site.rs").read_text()
    body+=Path("oracle/adapter/recorded.rs").read_text()
    body+=Path("oracle/adapter/open.rs").read_text()+Path("oracle/adapter/locate.rs").read_text()
    body+=Path("oracle/adapter/restore.rs").read_text()
    body+=Path("oracle/adapter/preflight.rs").read_text()
    body+=Path("oracle/adapter/walk.rs").read_text()
    body+=Path("oracle/adapter/files.rs").read_text()
    used=set(re.findall(r"k::(ses_\w+)",body))
    entries=[]
    def inject(match):
        if match[1] not in used:
            return match[0]
        entries.append(match[1])
        signature=match[0].split("\n",1)[0]
        body=match[0][len(signature):].replace("    Ok(out_ret)",
            f'    if crate::ses_bindings::skip()=="replace_{match[1]}" '
            '{eprintln!("replaced {}",stringify!('+match[1]+')); return Ok(Default::default()); }\n    Ok(out_ret)')
        assert "replaced" in body
        return (signature+f'\n    if crate::ses_bindings::skip()=="{match[1]}" '
                '{eprintln!("omitted {}",stringify!('+match[1]+')); return Ok(Default::default()); }'+body)
    bindings=re.sub(r"^pub fn (ses_\w+)\(.*?\) -> Result<.*?> \{[^}]*?[\s\S]*?^}",inject,
                    (dest/"editing.rs").read_text(),flags=re.M)
    bindings+="""
fn skip()->&'static str {
    static KEY:std::sync::OnceLock<String>=std::sync::OnceLock::new();
    KEY.get_or_init(||std::env::var("SKIP").unwrap_or_default())
}
"""
    assert set(entries)==used and entries
    (examples/"ses_bindings.rs").write_text(bindings)
    run("cargo","rustc","--release","--offline","--locked","-p","exact-session","--example",
        "ses_edit","--","--cfg","adapted",f"-Lnative={dest}","-lstatic=editing",cwd=tree)
    exe=target/"release/examples/ses_edit"
    ref=Path("oracle/vectors.jsonl").read_text()
    actual=run(exe,env={**os.environ,"HOME":str(dest/"adapted"),"SKIP":""})
    assert actual==ref,"adapter diverged from Rust"
    for entry in entries:
        env={**os.environ,"HOME":str(dest/entry),"SKIP":entry}
        p=subprocess.run([exe],env=env,capture_output=True,text=True,timeout=60)
        assert "omitted "+entry in p.stderr and (p.returncode or p.stdout!=ref),entry
    for entry in entries:
        env={**os.environ,"HOME":str(dest/("replace_"+entry)),"SKIP":"replace_"+entry}
        p=subprocess.run([exe],env=env,capture_output=True,text=True,timeout=60)
        assert "replaced "+entry in p.stderr and (p.returncode or p.stdout!=ref),entry
    print("Matched edit adapter and rejected skips and replaced answers",entries,flush=True)
    generated=json.loads(run(exe,"generate",env={**os.environ,"SKIP":""}))
    assert generated["iterations"]>=1_000_000 and generated["invalid_utf8"]>0
    assert generated["headers"]>=1_000_000 and generated["instructions"]>=1_000_000 and generated["invalid_instructions"]>0
    assert all(generated[name]>=1_000_000 for name in ("compiler_diagnostics","input_diagnostics","names","publication","ranks","style_reads","spellings","values"))
    print(generated,flush=True)
    return dict(**generated,adapter_vectors=len(actual.rstrip("\n").split("\n")),adapter_skips_rejected=entries,adapter_replacements_rejected=entries)
