"""Fault each graph binding independently in a disposable Rust driver."""
import os, re, subprocess
from pathlib import Path
from run import RUST, run

def fault_source(out):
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
    return re.sub(pattern,fault,original),targets

def bypass(out):
    code,targets=fault_source(out)
    source=out/"bypass.rs"
    source.write_text(code+Path("oracle/bypass.rs").read_text())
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

def adapter_skips(work, out):
    """Call the actual overlay through public Rust APIs in a separate build."""
    from adapter.integrate import binding
    from adapter.peers import libraries
    directory=out/"skips"
    directory.mkdir(exist_ok=True)
    lib=directory/"libgraph.a"
    lib.unlink(missing_ok=True)
    lib.symlink_to(out/"libgraph.a")
    code,_=fault_source(out)
    (directory/"graph_api.rs").write_text(code)
    env={**os.environ,"RUSTFLAGS":binding(directory),"CARGO_TARGET_DIR":str(directory/"cargo")}
    crate,deps=libraries(work,env)
    drivers={
        "trace": ("vectors","init slot publish copy queue request dispatch count live next"),
        "cases": ("cases","values flags cache cache_read new_cache reindex_rows"),
        "extra": ("extra","columns previous later recycle"),
        "refusals": ("refusals","normalize_space"),
    }
    rejected={}
    for name,(expected,entries) in drivers.items():
        src=Path(__file__).with_name(name+".rs")
        exe=directory/name
        run("rustc","--edition=2024",*deps,f"-Ldependency={directory}",f"--extern=exact_layout={crate}",
            src,"-o",exe,cwd=RUST)
        answer=src.with_name(expected+".txt").read_text()
        assert run(exe,capture=True)==answer
        for entry in entries.split():
            target="la_graph_"+entry
            p=subprocess.run([exe],env={**env,"GRAPH_SKIP":target},capture_output=True,text=True,timeout=10)
            assert f"bypassed {target}" in p.stderr and (p.returncode!=0 or p.stdout!=answer), (target,p.stderr[:200])
            rejected[target]=name
    exe=directory/"publication"
    run("rustc","--edition=2024",*deps,f"-Ldependency={directory}",f"--extern=exact_layout={crate}",
        "--test",RUST/"layout/api/tests/publication.rs","-o",exe,cwd=RUST)
    run(exe,"--include-ignored",capture=True)
    for entry in ("acquire","grow_queue","handle","chunk_next","payload_status"):
        target="la_graph_"+entry
        p=subprocess.run([exe,"--include-ignored","--nocapture"],env={**env,"GRAPH_SKIP":target},
                         capture_output=True,text=True,timeout=30)
        assert f"bypassed {target}" in p.stderr and p.returncode!=0, target
        rejected[target]="publication"
    print("Graph adapter skips rejected",len(rejected))
    return rejected
