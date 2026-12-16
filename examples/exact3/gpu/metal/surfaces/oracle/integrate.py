"""Run the lead's combined graph and production overlays, keeping tests intact."""
from pathlib import Path
import os, shutil, subprocess, json, re, sys, platform

group=Path.cwd()
work=Path(os.environ["TMPDIR"]).resolve()/"integration"
work.mkdir(exist_ok=True)
os.environ["GM_WORK"]=str(work)
os.chdir(group.parent)
sys.path.insert(0,str(Path("oracle").resolve()))
import join, integration, calls
sys.path.insert(0,str(group.parent))
from public import probe
from surfaces.oracle.cases import verify

commands=[]
def run(args,log,expected_failure=False,**kwargs):
    print(log,flush=True)
    p=subprocess.run(args,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,**kwargs)
    (work/log).write_text(p.stdout)
    cmd=" ".join(map(str,args)).replace(str(work),"$GM_WORK").replace(os.environ["LASER"],"$LASER")
    commands.append(dict(command=cmd,exit=p.returncode))
    if bool(p.returncode)!=expected_failure:
        print(p.stdout[-4000:])
        raise RuntimeError(log)
    return p.stdout

def cargo(tree,*args):
    return ["cargo","test","--offline","--locked","--manifest-path",tree/"Cargo.toml","-p","exact-gpu-metal",*args]

def snapshot(tree):
    build=tree/"metal/build.rs"
    saved=build.read_text()
    fixture=tree/"metal/tests/snapshot_check.rs"
    assert not fixture.exists()
    try:
        build.write_text(saved.replace('fn main() {','fn main() {\n    println!("cargo:rustc-cfg=exact_world_snapshot");'))
        shutil.copyfile(group/"oracle/snapshot.rs",fixture)
        output=run(cargo(tree,"--test","snapshot_check"),"snapshot.log")
        assert "publish_and_replace ... ok" in output
        return integration.counts(output)
    finally:
        build.write_text(saved)
        fixture.unlink(missing_ok=True)

def live(tree):
    output=run(cargo(tree,"--test","pacing","--","--ignored"),"windowed.log")
    assert "pacing: 0 failures" in output and "host layer lifecycle: passed" in output
    return [line for line in output.splitlines() if line.startswith(("host layer lifecycle","live resize","cycles ","teardown ","pacing: "))]

def bypass(tree):
    from surfaces.oracle import overlay
    return overlay.bypass(tree,cargo,run)

def main():
    graph=join.joined(work,run,False)
    report=dict(commands=commands,graph=graph)
    report["wasm"]=json.loads(run(["node","oracle/portable.mjs",work/"metal_joined.wasm"],"wasm.log"))
    if platform.system()=="Darwin":
        src=Path(os.environ["RUST_TREE"]).resolve()/"gpu"
        tree=work/"gpu"
        if tree.exists(): shutil.rmtree(tree)
        shutil.copytree(src,tree,ignore=shutil.ignore_patterns("target",".git"))
        rows,observed=probe(tree,group,work,run,"record" in sys.argv)
        integration.overlay(tree,["joined"])
        report["source_controls"]=calls.check(src/"metal/src",tree/"metal/src",group/"oracle/entries")
        assert rows==observed("overlay-api.log")
        report["public_observations"]=len(rows)
        for name in ["src/window_tests.rs","src/window_change_tests.rs","tests/surface.rs","tests/pacing.rs","tests/window/cycles.rs","tests/window/host.rs"]:
            assert (src/"metal"/name).read_bytes()==(tree/"metal"/name).read_bytes()
        timed=run(cargo(tree,"--lib","the_present_conversion_is_timed","--","--ignored"),"conversion.log")
        assert "the_present_conversion_is_timed ... ok" in timed
        report["measurement"]=integration.counts(timed)
        for pkg in ["metal","painter"]:
            args=cargo(tree,"--no-fail-fast")
            args[7]="exact-gpu-"+pkg
            output=run(args,pkg+".log")
            report[pkg]=integration.counts(output)
            if pkg=="metal":
                assert "host layer lifecycle: passed" in output
                report["scoped_counts"]=verify(src/"metal",output+timed)
                report["surface_cases"]=re.findall(r"test ((?:window_tests::|window_change_tests::|host::)\w+) \.\.\. ok",output)
                chunk=output.split("Running tests/surface.rs")[1].split("test result:")[0]
                report["surface_cases"]+=re.findall(r"test (\w+) \.\.\. ok",chunk)
            else:
                assert "real_metal_memory_with_glyphs_blur_and_two_active_slots_stays_within_12_mib ... ok" in output
            print(pkg,report[pkg],flush=True)
        report["snapshot"]=snapshot(tree)
        save(report)
        from surfaces.oracle import overlay
        report["wrong_answers"]=overlay.wrong_answers(tree,cargo,run)
        save(report)
        report["runtime_controls"]=bypass(tree)
        save(report)
        try:
            report["windowed"]=live(tree)
        except (AssertionError, RuntimeError):
            # Preserve completed suites and the failing window result together.
            output=(work/"windowed.log").read_text()
            report["window_failure"]=[line for line in output.splitlines()
                                      if line.startswith(("FAIL ","pacing: ","NOT RUN here:","host layer lifecycle","live resize","cycles ","teardown "))]
            save(report)
            raise
    else:
        report["skipped"]=["Metal and painter require Apple"]
    save(report)

def save(report):
    (work/"report.json").write_text(json.dumps(report,indent=2)+"\n")
    evidence=group/"evidence.json"
    data=json.loads(evidence.read_text())
    assert data["compiler"]==os.environ["K_PIN"] and data["exact3"]==os.environ["EXACT3_PIN"]
    data["rung3"]=report
    evidence.write_text(json.dumps(data,indent=2)+"\n")

if __name__=="__main__": main()
