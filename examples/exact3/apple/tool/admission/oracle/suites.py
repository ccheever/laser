import os,re,sys,shutil
from pathlib import Path
from check import root,work,tree,tool,run
rust=Path(os.environ["RUST_TREE"]).resolve()
provider_files=["src/admit.rs","src/lib.rs","src/selection.rs","src/selection/fields.rs","src/selection/canvas.rs","src/build/ahap.rs","src/build/haptics.rs"]
def restore():
    for name in provider_files:
        shutil.copyfile(rust/"apple/tool"/name,tool/name)
    for name in ["build.rs","src/at_bridge.rs","src/selection/at_views.rs","src/selection/at_test_inputs.rs","src/sample.rs"]:
        assert not (rust/"apple/tool"/name).exists()
        (tool/name).unlink(missing_ok=True)
    shutil.copyfile("../vendor/engine/core_plan/bytecode/oracle/adapter/tables.rs",tool/"examples/at_core_tables.in")

def suite(name,package,args,filters=()):
    isolated=os.environ.copy()
    home=work/"home"
    home.mkdir(exist_ok=True)
    isolated.setdefault("CARGO_HOME",str(Path.home()/".cargo"))
    isolated.setdefault("RUSTUP_HOME",str(Path.home()/".rustup"))
    isolated.update(HOME=str(home),TMPDIR=str(Path(os.environ["LANE_ROOT"])/"scratch" if "LANE_ROOT" in os.environ else work),CLANG_MODULE_CACHE_PATH=str(work/"clang"),SWIFT_MODULECACHE_PATH=str(work/"swift"))
    cmd=["cargo","test","--offline","--locked","-p",package,*args,"--","--test-threads=1",*filters]
    log,row=run(name,cmd,3,tree,None,isolated)
    summary=re.findall(r"test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored; \d+ measured; (\d+) filtered out",log)
    if "--no-fail-fast" not in cmd: summary=summary[-1:]
    row.update(zip(("passed","failed","ignored","filtered"),[sum(map(int,c)) for c in zip(*summary)]))
    row["suites"]=len(summary)
    row["failures"]=re.findall(r"^test (.+) \.\.\. FAILED$",log,re.M)
    if row["exit"] or not summary:
        failures=re.findall(r"^thread .* panicked at [^\n]+\n[^\n]*",log,re.M)
        tail=log[-1800:]
        row["output"]=("\n".join(m for m in failures if m not in tail)+"\n"+tail).strip().replace(str(work),"$WORK")
        if "LANE_ROOT" in os.environ:
            row["output"]=row["output"].replace(os.environ["LANE_ROOT"],"$LANE_ROOT")
    print(name,row.get("passed"),row["failures"],flush=True)
    return row

def group(prefix):
    return [suite(prefix+"_units","exact-apple-tool",["--lib"],["admit::tests::"]),
            suite(prefix+"_scene","exact-apple-tool",["--test","scene_admission"]),
            suite(prefix+"_lib","exact-apple-tool",["--lib"],["--skip","terminating_an_exited_process_is_done_and_a_refused_signal_is_not"]),
            suite(prefix+"_mac","exact-macos",["--no-fail-fast"])]
if __name__=="__main__":
    import json
    restore()
    (work/"stock.json").write_text(json.dumps(group("stock"),indent=2))
