"""kmutate runs this inside its private copy of the hook sources."""
from pathlib import Path
import os
import subprocess
import sys
import tempfile

sys.path.insert(0, str(Path("oracle").resolve()))
import hook_vectors
import native_report
import plan
import replay

with tempfile.TemporaryDirectory(dir=os.environ["AT_WORK"]) as tmp:
    folder = Path(tmp)
    name = "fault.lsrk"
    body = replay.assemble(folder)
    if sys.argv[1] == "plan":
        (folder / "apple_tool.lsrk").write_text(body)
        count, tests = hook_vectors.tables()
        source = plan.program() + tests
    else:
        count, tests = hook_vectors.hooks()
        source = body + "\n" + tests
    if sys.argv[2] == "fast":
        source = source.replace("pub fn test_", "@export_abi\npub fn test_")
        (folder / name).write_text(source)
        subprocess.run([os.environ["LASER"], "build", name, "--dev", "--lean",
                        "--target=wasm32", "-o", "fault.wasm"], cwd=folder, check=True)
        subprocess.run(["node", "oracle/wasm.js", str(folder / "fault.wasm"), str(count)], check=True)
        sys.exit(0)
    (folder / name).write_text(source)
    env = os.environ.copy()
    if env.get("AT_SDKROOT"):
        env["SDKROOT"] = env["AT_SDKROOT"]
    native_report.run(folder, env, name, count)
