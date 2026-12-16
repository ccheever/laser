"""Audit the real entry points in both Cargo suites and in the example."""
from pathlib import Path
import os, re, subprocess
import overlay, answers


def flags(abi):
    opts = f"-Ldependency={abi} --extern=laser_style={abi}/liblaser_style.rlib"
    return dict(RUSTFLAGS=opts,RUSTDOCFLAGS=opts)


def suites(c,folder,env):
    result = {}
    for package in ("exact-kernel-style","exact-svg-file"):
        trace = c.work/(package+".trace")
        trace.write_text("")
        opts = dict(env,KS_TRACE_PATH=str(trace)) if env else None
        log = c.cargo(folder,"test","-p",package,"--","--nocapture",env=opts)
        rows = re.findall(r"test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored; .*? (\d+) filtered out",log)
        assert rows and all(a==b==d=="0" for _,a,b,d in rows),log
        result[package] = sum(int(n) for n,*_ in rows)
        assert result[package]
        if package=="exact-kernel-style":
            for case in c.stage["shape_tests"]:
                assert case+" ... ok" in log, (case,log[-600:])
        if env:
            calls = sorted(set(trace.read_text().splitlines()))
            c.stage.setdefault("bindings",{})[package]=calls
            assert "ks_clip_dispatch" in calls and "ks_shape_outside_parse" in calls
            if package=="exact-kernel-style":
                assert "ks_corner_outline" in calls and "ks_corner_inner_outline" in calls
            print(package,calls,flush=True)
        print(folder,package,result[package],flush=True)
    return result


def audit(c,here,env):
    example=c.target/"integrated/release/examples/shapes"
    trace=c.work/"audit.trace"
    def invoke(exe,mode="",name=""):
        trace.write_text("")
        opts=dict(KS_SKIP_K="",KS_CHANGE="",KS_TRACE_PATH=str(trace))
        if mode:
            opts[mode]=name
        proc=subprocess.run([exe],env=dict(os.environ,**opts),capture_output=True,timeout=60)
        return proc, set(trace.read_text().splitlines())
    modes={"KS_SKIP_K":"skipped_calls","KS_CHANGE":"changed_answers"}
    for key in modes.values():
        c.stage[key]={}
    for exe,files in [(example,list((here/"adapter").glob("*.rs"))),
                      (c.work/"shape_constants",[here/"constants.rs"])]:
        control,names=invoke(exe)
        assert control.returncode==0 and control.stdout
        if exe==example:
            assert control.stdout==(here/"vectors.txt").read_bytes()
        entries=answers.entries(files)
        assert entries==names,(entries-names,names-entries)
        for mode,key in modes.items():
            for name in sorted(names):
                fault,touched=invoke(exe,mode,name)
                assert name in touched and (fault.returncode or fault.stdout!=control.stdout),(mode,name)
                c.stage[key][name]=dict(exit=fault.returncode,output_changed=fault.stdout!=control.stdout)
            command=str(exe).replace(str(c.target),"$CARGO_TARGET_DIR")
            c.stage["commands"].append(f"{mode}=<each binding of {exe.name}> {command}")
    for key in modes.values():
        print(key,"refused",len(c.stage[key]),flush=True)


def compare(g):
    c=g.c
    env=flags(g.abi)
    c.stage=c.report["rung3"]
    integrated=g.prepare("integrated")
    overlay.apply(integrated)
    stock=c.work/"stock"
    cases=[]
    for rel in ("corner/tests.rs","shape.rs","clip.rs"):
        path=Path("kernel/style/src")/rel
        source=(c.rust/path).read_text()
        assert source==(stock/path).read_text()
        cases_src=source if rel=="corner/tests.rs" else source[source.index("#[cfg(test)]"):]
        assert (integrated/path).read_text().endswith(cases_src)
        tests=re.findall(r"#\[test\]\s+fn (\w+)",cases_src)
        assert tests
        cases.extend(rel.split("/")[0].split(".")[0]+"::tests::"+test for test in tests)
    c.stage["shape_tests"]=cases
    g.example("integrated",env)
    audit(c,g.here,env)
    c.stage["overlay"]=suites(c,"integrated",env)
    c.stage["stock"]=suites(c,"stock",None)
    assert c.stage["stock"]==c.stage["overlay"]
