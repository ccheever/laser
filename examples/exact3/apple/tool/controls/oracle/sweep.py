"""kmutate runs this inside its private copy of the hook sources."""
from pathlib import Path
import os
import sys
import tempfile

sys.path.insert(0, str(Path("oracle").resolve()))
import native_report
import plan
import replay

with tempfile.TemporaryDirectory(dir=os.environ["AT_WORK"]) as tmp:
    folder = Path(tmp)
    name = "fault.lsrk"
    body = replay.assemble(folder)
    if sys.argv[1] == "plan":
        (folder / "apple_tool.lsrk").write_text(body)
        count, tests = plan.fixtures()
        source = plan.program() + tests
    else:
        rows = replay.inputs()
        count = len(rows) + 1
        source = body + "\n" + replay.replay(rows) + Path("controls/oracle/limits.lsrk").read_text()
    (folder / name).write_text(source)
    env = os.environ.copy()
    if env.get("AT_SDKROOT"):
        env["SDKROOT"] = env["AT_SDKROOT"]
    native_report.run(folder, env, name, count)
