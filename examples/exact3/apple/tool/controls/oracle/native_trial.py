"""Run the native parity stage if the fast Wasm test did not refuse a fault."""
import os
from pathlib import Path
import sys

import native_report

name = sys.argv[1]
imports, body = Path(name + ".lsrk").read_text().split("\n\n", 1)
tests = Path("assertions.txt").read_text().replace("@export_abi\npub fn test_", "pub fn test_")
unit = imports + "\n" + Path("dependencies.txt").read_text() + body + "\n" + tests
Path("native_trial.lsrk").write_text(unit)
env = os.environ.copy()
if env.get("AT_SDKROOT"):
    env["SDKROOT"] = env["AT_SDKROOT"]
native_report.run(Path.cwd(), env, "native_trial.lsrk", tests.count("pub fn test_at_"))
