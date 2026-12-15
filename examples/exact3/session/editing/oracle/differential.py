"""Omit every used generated call in turn and check the whole observed trace."""
import os
from pathlib import Path
import re
import resource
import subprocess
from adapter.install import writer


def compare(run,tree,target,dest):
    resource.setrlimit(resource.RLIMIT_CORE,(0,resource.getrlimit(resource.RLIMIT_CORE)[1]))
    examples=tree/"session/examples"
    body=writer((tree/"session/src/edit_stage.rs").read_text())
    (examples/"overlay.rs").write_text(body.replace("use ses_bindings as k;","use crate::ses_bindings as k;"))
    used=set(re.findall(r"k::(ses_\w+)",body))
    entries=[]
    def inject(match):
        if match[1] not in used:
            return match[0]
        entries.append(match[1])
        return (match[0]+f'\n    if std::env::var("SKIP").as_deref()==Ok("{match[1]}") '
                '{eprintln!("omitted {}",stringify!('+match[1]+')); return Ok(Default::default()); }')
    bindings=re.sub(r"^pub fn (ses_\w+)\(.*?\) -> Result<.*?> \{",inject,
                    (dest/"editing.rs").read_text(),flags=re.M)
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
    print("Matched edit adapter and rejected skips",entries,flush=True)
    return dict(adapter_vectors=len(actual.splitlines()),adapter_skips_rejected=entries)
