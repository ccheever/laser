"""Install the other writers' real adapters over the same native archive."""
import importlib.util, os, re, shutil, sys
from pathlib import Path

def install(ctx):
    sys.modules["check"]=ctx
    ctx.evidence=ctx.report
    sys.path.insert(0,str(ctx.parent/"oracle"))
    sys.path.insert(0,str(ctx.parent/"admission/oracle"))
    os.chdir(ctx.parent/"admission")
    try:
        import link
        # The installer reads relative paths in the admission directory.
        link.root=Path.cwd()
        (ctx.work/"joined_abi").mkdir(exist_ok=True)
        shutil.copyfile(ctx.work/"abi/apple_join.rs",ctx.work/"joined_abi/apple_join.rs")
        link.install()
        os.chdir(ctx.parent/"devices")
        spec=importlib.util.spec_from_file_location("device_adapter",Path("oracle/integration.py"))
        devices=importlib.util.module_from_spec(spec)
        spec.loader.exec_module(devices)
        devices.install(Path(os.environ["RUST_TREE"]),ctx.tree)
        shutil.copyfile(ctx.parent/"oracle/adapter/build.rs",ctx.tool/"build.rs")
        # Both installers now use the selection bridge's generated ABI.
        path=ctx.tool/"src/interactive.rs"
        source=path.read_text()
        start=source.index("pub(crate) mod device_ffi {")
        end=source.index("\n}",start)+2
        path.write_text(source[:start]+"pub(crate) use crate::at_bridge as device_ffi;"+source[end:])
    finally: os.chdir(ctx.root)

def verify_tests(ctx):
    import csv
    rust=Path(os.environ["RUST_TREE"])
    manifest=csv.DictReader((ctx.parent/"GROUPS.tsv").read_text().splitlines(),delimiter="\t")
    expected,=[r["paths"].split(",") for r in manifest if r["group"]=="access"]
    rows=list(csv.DictReader(Path("coverage.csv").read_text().splitlines()))
    assert sorted(r["rust_path"] for r in rows)==sorted(expected)
    ctx.report["coverage"]=dict(files=len(rows),lines=sum(int(r["rust_lines"]) for r in rows))
    for row in rows:
        assert (row["kind"],row["status"],row["rung"])==("test","partial","1")
        f=row["rust_path"]
        assert (ctx.tree/f).read_bytes()==(rust/f).read_bytes()
        assert (rust/f).read_bytes().count(b"\n")==int(row["rust_lines"])

def isolation(ctx):
    env=os.environ.copy()
    home=ctx.work/"home"
    home.mkdir(exist_ok=True)
    env.setdefault("CARGO_HOME",str(Path.home()/".cargo"))
    env.setdefault("RUSTUP_HOME",str(Path.home()/".rustup"))
    env.update(HOME=str(home),TMPDIR=str(ctx.work),CLANG_MODULE_CACHE_PATH=str(ctx.work/"clang"),
               SWIFT_MODULECACHE_PATH=str(ctx.work/"swift"))
    return env

def suites(ctx,prefix):
    verify_tests(ctx)
    env=isolation(ctx)
    env["TMPDIR"]=str(ctx.work)
    env.pop("EXACT_TEST_BOOTED_SIMULATOR",None)
    env.pop("EXACT_STATUS_PANIC_DELETE_CHILD",None)
    results=[]
    for name,package,args in [
        ("accessibility","exact-apple-tool",["--test","accessibility"]),
        ("alerts","exact-apple-tool",["--test","alerts"]),
        ("identifiers","exact-apple-tool",["--test","test_identifiers"]),
        ("library","exact-apple-tool",["--lib","--","--skip","terminating_an_exited_process_is_done_and_a_refused_signal_is_not"]),
        ("dependent","exact-macos",["--no-fail-fast"])]:
        cmd=ctx.cargo[:-1]+[package]+args
        if "--" not in cmd: cmd.append("--")
        cmd+=["--test-threads=1"]
        log,row=ctx.run(prefix+"_"+name,cmd,3,ctx.tree,env,allow=True)
        summary=re.findall(r"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored; \d+ measured; (\d+) filtered out",log)
        if "--no-fail-fast" not in cmd: summary=summary[-1:]
        if not summary: raise RuntimeError(row)
        totals=list(map(sum,zip(*(map(int,x) for x in summary))))
        row.update(zip(("passed","failed","ignored","filtered"),totals))
        row.update(suites=len(summary),failures=sorted(re.findall(r"^---- (.+) stdout ----$",log,re.M)))
        assert row["failed"]==len(row["failures"])
        assert bool(row["exit"])==bool(row["failed"]),row
        assert sum(totals)>0,row
        if row["exit"]:
            lines=[x for x in log.splitlines() if "Swift has" in x or "Metal tool " in x or "xcrun: error:" in x or x.startswith(("Error: ","ld: ","thread "))]
            row["diagnostics"]=ctx.clean("\n".join(lines))
        results.append((totals,row["exit"],row["failures"]))
        print(totals,row["failures"])
    return results
