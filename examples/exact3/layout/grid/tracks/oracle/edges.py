"""Run the same boundary vectors against pinned tracks and the K adapter."""
import os, re, shutil
from pathlib import Path

def edges(run,rust,work,abi):
    from integration import install
    dst=work/"overlay"
    if not dst.exists():
        from instrument import expose
        shutil.copytree(rust,dst,symlinks=True,ignore=shutil.ignore_patterns(".git","target"))
        expose(dst)
    if abi:
        install(rust,work,abi)
    grid=dst/"layout/grid"
    source=grid/"src/tracks.rs"
    original=source.read_text()
    case=grid/"tests/audit_edges.rs"
    common=(grid/"tests/grid_solver.rs").read_text().split("fn fixture(")[0]
    case.write_text(common+Path("oracle/e2e.rs").read_text())
    try:
        source.write_text(original+Path("oracle/edges.rs").read_text())
        log=run("cargo","test","--offline","--locked","-p","exact-layout-grid","--lib","--test",
                "audit_edges","--no-fail-fast","--","audit_edges",cwd=dst,
                env=dict(os.environ,CARGO_TARGET_DIR=str(work/"edge-target")))
        names=sorted(re.findall(r"test (\S*audit_edges\S*) \.\.\. ok",log))
        assert names and "audit_edges_override" in names
        print(names,flush=True)
        return names
    finally:
        source.write_text(original)
        case.unlink()
