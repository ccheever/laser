"""Audit the real entry points in both Cargo suites and in the example."""
from pathlib import Path
import os, re, subprocess
import overlay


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
            assert "ks_clip_path_parse" in calls and "ks_shape_outside_parse" in calls
            if package=="exact-kernel-style":
                assert "ks_corner_outline" in calls and "ks_corner_inner_outline" in calls
            print(package,calls,flush=True)
        print(folder,package,result[package],flush=True)
    return result


def audit(c,here,env):
    exe=c.target/"integrated/release/examples/shapes"
    trace=c.work/"audit.trace"
    def invoke(skip):
        trace.write_text("")
        proc=subprocess.run([exe],env=dict(os.environ,**env,KS_TRACE_PATH=str(trace),KS_SKIP_K=skip),
                            capture_output=True,timeout=60)
        return proc, set(trace.read_text().splitlines())
    control,names=invoke("")
    assert control.returncode==0 and control.stdout==(here/"vectors.txt").read_bytes()
    entries=set(re.findall(r"k::(ks_\w+)\(","\n".join(p.read_text() for p in (here/"adapter").glob("*.rs"))))
    assert entries==names,(entries-names,names-entries)
    refused={}
    for name in sorted(names):
        fault,touched=invoke(name)
        assert name in touched and (fault.returncode or fault.stdout!=control.stdout),name
        refused[name]=dict(exit=fault.returncode,output_changed=fault.stdout!=control.stdout)
    print("skipped bindings refused",len(refused),flush=True)
    c.stage["skipped_calls"]=refused
    c.stage["commands"].append("KS_SKIP_K=<each skipped_calls key> $CARGO_TARGET_DIR/integrated/release/examples/shapes")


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
