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
        source.write_text(original+"\n"+Path("oracle/edges.rs").read_text())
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

def skip_faults(run, work):
    """Return before each native call, one boundary at a time.

    Faults only touch the throwaway bindings. Integration reinstalls the
    original files and links from a separate Cargo target directory.
    """
    import json

    dst = work / "overlay"
    grid = dst / "layout/grid"
    native = grid / "gd_tracks"
    lib = native / "lib.rs"
    lib.write_text(lib.read_text().replace("#![no_std]", ""))
    # The low-word entry points and prevalidated requests are for joined
    # K consumers. The Rust adapter always uses the full native interfaces.
    joined = {"gd_intrinsic_stage_apply", "gd_track_select", "begin", "requested"}
    entries = []

    def inject(match):
        name = match[1]
        if name in joined:
            return match[0]
        entries.append(name)
        result = "LaserError::Fail(42)" if name.startswith("gd_") else "Error::Refused"
        return match[0] + f'''
        if std::env::var("GD_SKIP_CALL").as_deref() == Ok("{name}") {{
            std::eprintln!("skipped {name}");
            return Err({result});
        }}
        '''

    for file, prefix in [("tracks.rs", "(gd_\\w+)"), ("session.rs", "r#(\\w+)")]:
        path = native / file
        pattern = r"pub fn " + prefix + r"\([^\n]*\) -> Result<[^\n]+\{"
        path.write_text(re.sub(pattern, inject, path.read_text()))

    src = grid / "src/tracks.rs"
    source = src.read_text()
    # These two methods both call publish. Test their individual effects too.
    for name in ("or_insert", "max_insert"):
        entries.append(name)
        at = source.index("{", source.index("pub fn "+name+"(")) + 1
        source = source[:at] + f'''
        if std::env::var("GD_SKIP_CALL").as_deref() == Ok("{name}") {{
            eprintln!("skipped {name}");
            return;
        }}
        ''' + source[at:]
    src.write_text(source + "\n" + Path("oracle/edges.rs").read_text())
    assert {"gd_unit", "gd_track_select_wide", "advance", "publish"} <= set(entries)
    env = dict(os.environ, CARGO_TARGET_DIR=str(work / "edge-target"))
    log = run("cargo", "test", "--offline", "--locked", "-p", "exact-layout-grid",
              "--lib", "--no-run", "--message-format=json", cwd=dst, env=env)
    rows = [json.loads(line) for line in log.splitlines() if line.startswith("{")]
    exe, = [Path(row["executable"]) for row in rows if row.get("executable")
            and row["target"]["name"] == "exact_layout_grid"]
    case = "tracks::audit_edges::entries"
    assert case + " ... ok" in run(exe, "--exact", case)
    for name in entries:
        log = run(exe, "--exact", case, env=dict(env, GD_SKIP_CALL=name), reject=True)
        assert "skipped " + name in log and case + " ... FAILED" in log, (name, log)
    return entries
