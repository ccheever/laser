"""Replay the original Rust scenarios against the live K adapter too."""
import json
import os
from pathlib import Path
import subprocess
import sys

def replay():
    target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
    work=target/"layout-api/txn_overlay"
    out=target/"txn"
    examples=work/"layout/api/examples"
    flags=f"-Ldependency={out} --extern=txn_k={out/'libtxn_k.rlib'}"
    env={**os.environ,"RUSTFLAGS":flags,"CARGO_TARGET_DIR":str(out/"adapted")}
    env.pop("CCC_OVERRIDE_OPTIONS",None)
    results={}
    for case in ("turns","roots"):
        name="adapter_"+case
        path=examples/(name+".rs")
        # Use the very same inputs and common driver as the Cargo overlay.
        body=Path("oracle",case+".rs").read_text().replace('#[path="common.rs"]','#[path="common/mod.rs"]')
        path.write_text(body)
        cmd=["cargo","run","--offline","--locked","--release","-p","exact-layout","--example",name]
        try:
            p=subprocess.run(cmd,cwd=work,env=env,text=True,capture_output=True)
            if p.returncode:
                print(p.stderr[-2000:])
                p.check_returncode()
            expected=Path("oracle",case+".txt").read_text()
            (out/(name+".txt")).write_text(p.stdout)
            assert p.stdout==expected,case
            results[case]=dict(command=" ".join(cmd),rows=len(p.stdout.splitlines()))
            print(name,results[case]["rows"],"rows match")
        finally:
            path.unlink(missing_ok=True)
    return results

def combined():
    here=Path.cwd()
    sys.path[:0]=[str(here/"oracle"),str(here.parent/"oracle")]
    from integrate import integrate
    os.chdir(here)
    suites,products=integrate(with_styles=True)
    assert all(s["exit"]==0 and s["passed"]>0 and s["ignored"]==0 for s in suites)
    from runtime import probe
    return dict(suites=suites,products=products,skips=probe())

if __name__=="__main__":
    # This is the final step of check.sh, after the suites have succeeded.
    target=Path(os.environ["CARGO_TARGET_DIR"]).resolve()
    data=json.loads((target/"txn/pending.json").read_text())
    sys.path.insert(0,str(Path("oracle").resolve()))
    from test_reports import complete
    for report,name in [(data["rung2"]["tests"],"replay"),(data["rung2"]["answer_tests"],"answers_test"),
                        (data["style_forms"]["test"],"style_cases")]:
        path=target/"txn"/(name+".lsrk")
        complete(report,path)
        assert report["ok"]
        report["entries"][0]["path"]=path.name
    data["rung3"]["adapter_vectors"]=replay()
    data["rung3"]["with_styles"]=combined()
    report=target/"txn/evidence.json"
    report.write_text(json.dumps(data,indent=2)+"\n")
    print("evidence",report)
    # The lead runs a disposable group copy and deletes its snapshot first.
    if Path.cwd().is_relative_to(target/"layout-api") and not Path("evidence.json").exists():
        Path("evidence.json").write_bytes(report.read_bytes())
