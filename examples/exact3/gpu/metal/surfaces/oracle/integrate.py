"""Run the lead's combined graph and production overlays, keeping tests intact."""
from pathlib import Path
import hashlib, os, shutil, subprocess, json, re, sys, platform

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
    cmd=" ".join(map(str,args)).replace(str(work),"$GM_WORK").replace(os.environ["CARGO_TARGET_DIR"],"$CARGO_TARGET_DIR").replace(os.environ["LASER"],"$LASER")
    commands.append(dict(command=cmd,exit=p.returncode))
    if expected_failure is not None and bool(p.returncode)!=expected_failure:
        print(p.stdout[-4000:])
        raise RuntimeError(log)
    return p.stdout

def cargo(tree,*args):
    # Cargo may give two path copies of this package the same artifact
    # name. Do not let one tree reuse the other's test executables.
    target=["--target-dir",work/"stock-target"] if tree==work/"stock" else []
    return ["cargo","test","--offline","--locked","--manifest-path",tree/"Cargo.toml","-p","exact-gpu-metal",*target,*args]

def executable(output,tag,joined):
    (binary,)=re.findall(r"Running (?:unittests src/lib.rs|tests/pacing.rs) \((.+)\)",output)
    path=Path(binary)
    nm=run(["nm",path],tag+"-symbols.log")
    names=sorted(set(re.findall(r" T _(laser_gm_surfaces_\w+)$",nm,re.M)))
    required={"laser_gm_surfaces_"+s for s in ("extent","pick","reservation","stop_at")}
    if joined:
        assert required.issubset(names),(tag,names)
    else:
        assert not names,(tag,names)
    return dict(sha256=hashlib.sha256(path.read_bytes()).hexdigest(),surface_symbols=names)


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

def held(tree,label):
    path=tree/"metal/src/surface.rs"
    original=path.read_text()
    try:
        name="surface::held_update_matches_its_own_extent"
        source=original+"\n"+(group/"oracle/held.rs").read_text()
        path.write_text(source)
        cmd=cargo(tree,"--lib",name,"--","--exact")
        output=run(cmd,label+"-held.log")
        assert name+" ... ok" in output
        result=integration.counts(output)
        if label=="joined":
            # Keep the K result on the no-pending path. On the held path
            # consume it and substitute M7's unconditional true.
            anchor="fits.is_some(), fits.unwrap_or(false)).unwrap()"
            assert source.count(anchor)==1
            path.write_text(source.replace(anchor,anchor+" || fits.is_some()"))
            log=run(cmd,"held-wrong-answer.log",expected_failure=True)
            assert name+" ... FAILED" in log and "held width differs" in log
            result["refused"]="held width differs"
        return result
    finally:
        path.write_text(original)

def stop_case(tree,label):
    name="pacing_tests::stopping_joins_the_pacing_thread"
    output=run(cargo(tree,"--lib",name,"--","--exact"),label+"-stop.log",expected_failure=None)
    exit_code=commands[-1]["exit"]
    binary=executable(output,label+"-stop",label=="joined")
    status=re.findall(r"^test "+re.escape(name)+r" \.\.\. (ok|FAILED)$",output,re.M)
    assert len(status)==1 and (status[0]=="ok")== (exit_code==0)
    return dict(name=name,status=status[0],load=os.getloadavg(),binary=binary)


def live(tree,log):
    load=os.getloadavg()
    output=run(cargo(tree,"--test","pacing","--","--ignored"),log,expected_failure=None)
    exit_code=commands[-1]["exit"]
    binary=executable(output,log.removesuffix(".log"),tree==work/"gpu")
    lines=output.splitlines()
    failures=[line for line in lines if line.startswith("FAIL ")]
    assert "host layer lifecycle: passed" in lines and any(x.startswith("live resize:") for x in lines)
    assert "pacing: "+str(len(failures))+" failures" in lines
    assert bool(exit_code)==bool(failures)
    # Named cases inside the custom harness, independent of cycle number.
    names=set()
    for line in failures:
        test,detail=line[5:].split(": ",1)
        if test in ("events","teardown"):
            test+="/"+re.split(r" cycle \d+:|:",detail,1)[0]
        names.add(test)
    return dict(exit=exit_code,binary=binary,failures=sorted(names),load_start=load,load_end=os.getloadavg(),
                output=[s for s in lines if s.startswith(("FAIL ","host layer lifecycle",
                        "live resize","cycles ","teardown ","NOT RUN here:","pacing: "))])

def suite(tree,pkg,log):
    args=cargo(tree,"--no-fail-fast")
    args[7]="exact-gpu-"+pkg
    output=run(args,log,expected_failure=None)
    parts=re.findall(r"test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored",output)
    names=sorted(re.findall(r"^test (.+?) \.\.\. FAILED$",output,re.M))
    counts=dict(zip(["passed","failed","ignored"],[sum(map(int,ns)) for ns in zip(*parts)]))
    assert parts and counts["failed"]==len(names)
    assert bool(commands[-1]["exit"])==bool(names)
    assert "could not compile" not in output and "process didn't exit successfully" not in output
    return output,counts,names

def stock_copy(src):
    tree=work/"stock"
    if not tree.exists():
        shutil.copytree(src,tree,ignore=shutil.ignore_patterns("target",".git"))
    return tree


def bypass(tree):
    from surfaces.oracle import overlay
    return overlay.bypass(tree,cargo,run)

def main():
    graph=join.joined(work,run,False)
    report=dict(commands=commands,graph=graph)
    report["wasm"]=json.loads(run(["node","oracle/portable.mjs",work/"metal_joined.wasm"],"wasm.log"))
    if platform.system()=="Darwin":
        # Limit GPU contention equally. A single worker puts the test
        # label on the allocation sample line, breaking lifecycle.rs.
        os.environ["RUST_TEST_THREADS"]="2"
        report["test_threads"]=os.environ["RUST_TEST_THREADS"]
        src=Path(os.environ["RUST_TREE"]).resolve()/"gpu"
        tree=work/"gpu"
        if tree.exists(): shutil.rmtree(tree)
        shutil.copytree(src,tree,ignore=shutil.ignore_patterns("target",".git"))
        # copytree preserves the original timestamp. A cached Cargo build
        # script can otherwise keep the previous overlay on the stock run.
        (tree/"metal/build.rs").touch()
        rows,observed=probe(tree,group,work,run,"record" in sys.argv)
        if (work/"stock").exists(): shutil.rmtree(work/"stock")
        stock_tree=stock_copy(src)
        (stock_tree/"metal/build.rs").touch()
        report["held"]={"stock":held(stock_tree,"stock")}
        report["detach"]={"stock":stop_case(stock_tree,"stock")}
        integration.overlay(tree,["joined"])
        report["source_controls"]=calls.check(src/"metal/src",tree/"metal/src",group/"oracle/entries")
        report["answer_controls"]=calls.controls(src/"metal/src",tree,group,work,cargo,run)
        assert rows==observed("overlay-api.log")
        report["public_observations"]=len(rows)
        report["held"]["joined"]=held(tree,"joined")
        report["detach"]["joined"]=stop_case(tree,"joined")
        save(report)
        for name in ["src/window_tests.rs","src/window_change_tests.rs","tests/surface.rs","tests/pacing.rs","tests/window/cycles.rs","tests/window/host.rs"]:
            assert (src/"metal"/name).read_bytes()==(tree/"metal"/name).read_bytes()
        timed=run(cargo(tree,"--lib","the_present_conversion_is_timed","--","--ignored"),"conversion.log")
        assert "the_present_conversion_is_timed ... ok" in timed
        report["measurement"]=integration.counts(timed)
        regressions=[]
        detach=report["detach"]
        if detach["stock"]["status"]=="ok" and detach["joined"]["status"]!="ok":
            regressions.append(detach["joined"]["name"])
        for pkg in ["metal","painter"]:
            output,counts,failed=suite(tree,pkg,pkg+".log")
            report[pkg]=counts
            if failed:
                _,control,stock=suite(stock_copy(src),pkg,"stock-"+pkg+".log")
                report[pkg+"_failures"]=dict(joined=failed,stock=stock,stock_counts=control)
                save(report)
                assert sum(counts.values())==sum(control.values())
                regressions.extend(sorted(set(failed)-set(stock)))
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
        control=live(stock_copy(src),"stock-windowed.log")
        report["stock_windowed"]=control
        save(report)
        joined=live(tree,"windowed.log")
        assert joined["binary"]["sha256"]!=control["binary"]["sha256"]
        report["joined_binary"]=joined["binary"]
        report["windowed"]=joined["output"]
        if joined["failures"]:
            report["window_failure"]=joined["output"]
        added=sorted(set(joined["failures"])-set(control["failures"]))
        report["live_comparison"]=dict(joined=joined["failures"],stock=control["failures"],
            added=added,joined_load=[joined["load_start"],joined["load_end"]])
        regressions.extend(added)
        report["regressions"]=regressions
        save(report)
        print("windowed failures",joined["failures"],"stock",control["failures"],flush=True)
        assert not regressions,regressions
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
