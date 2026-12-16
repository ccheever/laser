"""Compile one invocation-scoped owner outside the portable binding."""
import json
import runpy
from pathlib import Path
from run import run,scratch,here
from groups import fragment

root=Path(__file__).resolve().parents[1]
def build():
    paths=["shared/breaks.lsrk","shared/bands.lsrk","shared/balance_poll.lsrk","selection/balance.lsrk",
           "vendor/layout/unit/types.lsrk","vendor/layout/unit/lib.lsrk","selection/store.lsrk"]
    source="\n".join(fragment(here/p) for p in paths)
    compile_owner=runpy.run_path(str(here/"bidi/oracle/build.py"))["build"]
    result=compile_owner(run,scratch,source,"te_selection","TeSelectionOwner",root/"owner.lsrk")
    (scratch/"selection_owner.json").write_text(json.dumps(result))
    return result

def build_payload():
    source="\n".join(fragment(here/p) for p in ("shared.lsrk","shared/placements.lsrk","shared/flow.lsrk","shared/columns.lsrk","shared/runs.lsrk","shared/levels.lsrk","shared/discretionary.lsrk"))
    compile_owner=runpy.run_path(str(here/"bidi/oracle/build.py"))["build"]
    (scratch/"payload.lsrk").write_text(fragment(root/"payload.lsrk"))
    result=compile_owner(run,scratch,source,"te_payload","TeSelectionLines",scratch/"payload.lsrk")
    (scratch/"payload_owner.json").write_text(json.dumps(result))
