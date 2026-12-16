"""Compose the same providers used by the Android lead, in scratch only."""
from pathlib import Path
import os
import runpy
import subprocess
import sys
import json

def install(pkg, oracle):
    root = oracle.parents[1]
    work = Path(os.environ["TMPDIR"]).resolve()
    tree = pkg.parents[1]
    # In a parent run, the other groups have already been composed.
    if work.name == "window":
        import combined
        import navigation
        import check
        inputs = combined.joined(work, ["navigation", "session", "window"])
        check.run([check.LASER, "build", "hybrid.lsrk", "--release", "--lean",
                   "--static-lib", "libfields.a", "--emit-abi", "abi"])
        navigation.install(root, pkg)
        runpy.run_path(str(root/"session/oracle/setup.py"))["install"](pkg, root/"session/oracle")
        (work/"joined.json").write_text(json.dumps(inputs))
    subprocess.run([sys.executable, root/"shared/oracle/app_provider.py",
                    work/"app-provider", tree], check=True)
