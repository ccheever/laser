"""Build from committed K sources and replay the audit corpus without Cargo."""
import os
from pathlib import Path
import subprocess
import sys

flow = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(flow.parent/"oracle"))
from assemble import scratch, here
from groups import fragment, members
from test_report import checked
import item_cases
import paragraph


def run(*args, failure=False):
    assert not failure
    return subprocess.check_output(args, cwd=scratch, text=True)


laser = os.environ["LASER"]
portable = [here/"vendor/base/007/text.lsrk", here/"shared.lsrk",
            here/"shared/flow.lsrk", *members("flow")]
(scratch/"flow.lsrk").write_text("\n".join(map(fragment, portable)))
for target in ("native64", "wasm32"):
    args = ["--emit-abi","abi"] if target=="native64" else ["-o","flow.wasm"]
    run(laser, "build", "flow.lsrk", "--lean", "--release", "--target="+target, *args)
for name, source, owner in (("owner",paragraph.source(),"TeFlowOwner"),
                            ("item_owner",item_cases.store_source(),"TeItemsOwner")):
    filename = name+".lsrk"
    (scratch/filename).write_text(source+"\n"+(flow/filename).read_text())
    run(laser,"build",filename,"--owner",owner,"--lean","--release",
        "--emit-abi",name,"--static-lib","lib"+name+".a")
tests="\n".join((flow/"oracle"/(n+".lsrk")).read_text()
                for n in ("paragraph","paragraph_bounds","audit_vectors"))
(scratch/"audit.lsrk").write_text(paragraph.source()+tests)
print(checked(run,laser,"audit.lsrk")["passed"], "audit tests per arm")
