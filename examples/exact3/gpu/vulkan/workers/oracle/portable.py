"""Run every portable test export through the lead's wasm32 runner."""
from pathlib import Path
import os
import re


def wasm(s,run,source,tests):
    path=s/(source+"32.lsrk")
    image=path.with_suffix(".wasm")
    text=(s/(source+".lsrk")).read_text()
    body,count=re.subn(r"(?m)^pub fn test_", "@export_abi\npub fn test_", text)
    assert count==tests and count>0
    path.write_text(body)
    out=run([os.environ["LASER"],"build",path,"--target=wasm32","--lean","--release","-o",image],source+"32.log",cwd=s)
    passed=int(run(["node","../oracle/wasm.cjs",image],source+"-wasm.log"))
    assert passed==count
    approved,total=map(int,re.search(r"LEAN (\d+)/(\d+)",out).groups())
    return dict(tests=passed,approved=approved,total=total,residual=total-approved)
