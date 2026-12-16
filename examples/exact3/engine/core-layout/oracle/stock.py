"""Run the reference and mixed packages with the same Cargo arguments on this host."""
import os
import json
import platform
from pathlib import Path
import re
import subprocess
import sys

PACKAGES=("exact-core-layout","exact-core-http","exact-core-plan","exact-core-cost")


def packages(tree, work, prefix=""):
    results={}
    for package in PACKAGES:
        env=os.environ.copy()
        if not prefix and package=="exact-core-layout":
            # rustdoc also resolves the generated session types in struct fields.
            env["RUSTDOCFLAGS"]="--extern cl_abi="+str(work/"linked/libcl_abi.rlib")
        if not prefix and package=="exact-core-cost":
            env["RUSTDOCFLAGS"]="-Ldependency="+str(work/"linked")
        cmd=["cargo","test","--offline","--locked","--no-fail-fast","-p",package]
        print(prefix+" ".join(cmd),file=sys.stderr,flush=True)
        path=work/(prefix+package+".log")
        with path.open("w") as log:
            p=subprocess.run(cmd,cwd=tree,env=env,stdout=log,stderr=subprocess.STDOUT)
        text=path.read_text()
        assert "!policy " not in text and "!lines " not in text, (package, "inline capture leaked into package run")
        assert "error: doctest failed" not in text and "error[E" not in text, package
        totals=[list(map(int,m)) for m in re.findall(r"test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored",text)]
        fails=sorted(re.findall(r"^test (\S+) \.\.\. FAILED$",text,re.M))
        results[package]=dict(command=" ".join(cmd),exit=p.returncode,passed=sum(a for a,b,c in totals),
                             failed=sum(b for a,b,c in totals),ignored=sum(c for a,b,c in totals),
                             failures=fails,targets=len(totals))
        print(prefix,results[package],file=sys.stderr,flush=True)
        if p.returncode:
            print(text[-1800:],file=sys.stderr)
        assert totals and results[package]["failed"]==len(fails) and bool(fails)==bool(p.returncode),package
    return results


if __name__=="__main__":
    work=Path(os.environ["work"]).resolve()
    tree=Path(os.environ["RUST_TREE"]).resolve()
    os.environ["CARGO_TARGET_DIR"]=str(work/"package-target")
    assert "RUSTC_WORKSPACE_WRAPPER" not in os.environ
    results=packages(tree,work,"stock-")
    record=dict(rust=os.environ["EXACT3_PIN"],rustc=subprocess.check_output(["rustc","--version"],text=True).strip(),
                host=platform.platform(),results=results)
    (work/"stock.json").write_text(json.dumps(record,indent=2)+"\n")
