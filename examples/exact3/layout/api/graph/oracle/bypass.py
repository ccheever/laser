"""Fault each graph binding independently in a disposable Rust driver."""
import os, re, subprocess
from pathlib import Path
from run import RUST, run

def bypass(out):
    original=(out/"graph_api.rs").read_text()
    pattern=r"(?m)^pub fn (la_(?:graph_\w+|fragment_arena_references))\([^\n]+\{\n"
    targets=re.findall(pattern,original)
    assert targets and len(set(targets))==len(targets)
    def fault(m):
        return m[0]+f'''    if std::env::var("GRAPH_SKIP").as_deref()==Ok("{m[1]}") {{
        eprintln!("bypassed {m[1]}");
        return Ok(Default::default());
    }}
'''
    source=out/"bypass.rs"
    source.write_text(re.sub(pattern,fault,original)+Path("oracle/bypass.rs").read_text())
    exe=out/"bypass"
    run("rustc","--edition=2024",source,f"-Lnative={out}","-lstatic=graph","-o",exe,cwd=RUST)
    for name in ["",*targets]:
        p=subprocess.run([exe],env={**os.environ,"GRAPH_SKIP":name},
                         capture_output=True,text=True,timeout=15)
        if not name:
            assert p.returncode==0,p.stderr
        else:
            assert p.returncode!=0 and f"bypassed {name}" in p.stderr,(name,p.stderr)
    print("Graph standalone binding skips rejected",len(targets))
    return targets
