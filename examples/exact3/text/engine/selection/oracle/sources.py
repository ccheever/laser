"""The portable unit and both owner units use only checked-in K sources."""
import json
import os
from pathlib import Path
import re
import runpy
import subprocess
import sys

owners = {
    "te_selection": ("TeSelectionOwner", "owner.lsrk", [
        "shared/breaks.lsrk", "shared/bands.lsrk", "shared/balance_poll.lsrk",
        "selection/balance.lsrk", "vendor/layout/unit/types.lsrk",
        "vendor/layout/unit/lib.lsrk", "selection/store.lsrk"]),
    "te_payload": ("TeSelectionLines", "payload.lsrk", [
        "shared.lsrk", "shared/placements.lsrk", "shared/flow.lsrk",
        "shared/columns.lsrk", "shared/runs.lsrk", "shared/levels.lsrk",
        "shared/discretionary.lsrk", "shared/item_rows.lsrk", "shared/mapped_sources.lsrk"]),
}

if __name__=="__main__":
    group = Path(__file__).resolve().parents[1]
    sys.path.insert(0, str(group.parent/"oracle"))
    from groups import fragment, members
    from assemble import here, scratch, link_contracts
    def laser(*args):
        print("laser", *args, flush=True)
        subprocess.run([os.environ["LASER"], *args], check=True, cwd=scratch)
    plan = runpy.run_path(str(group/"oracle/stage.py"))
    paths = [here/p for p in plan["support"]] + members("selection")
    portable = link_contracts("\n".join(fragment(p) for p in paths)+"\n")
    (scratch/"engine.lsrk").write_text(portable)
    for target in ["native64", "wasm32"]:
        args = ["--emit-abi", "native"] if target=="native64" else ["-o", "engine.wasm"]
        laser("build", "engine.lsrk", "--target="+target, "--release", "--lean", *args)
    for name,(kind,file,paths) in owners.items():
        source = "\n".join(fragment(here/p) for p in paths)
        private = re.sub(r"^@export_abi\n", "", source, flags=re.M).replace("pub fn ", "fn ")
        (scratch/(name+".lsrk")).write_text(private+"\n"+fragment(group/file))
        laser("build", name+".lsrk", "--owner", kind, "--lean", "--release",
              "--emit-abi", name, "--static-lib", "lib"+name+".a")
