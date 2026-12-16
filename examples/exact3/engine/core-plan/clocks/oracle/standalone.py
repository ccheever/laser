"""Build the three K libraries without finding or reading an Exact3 Rust tree."""
import json
import os
from pathlib import Path
import shutil
import sys
from bounded import run

os.chdir(Path(__file__).resolve().parents[1])
from owners import build_owners, dispatch
from replay import source

work = Path(os.environ["CARGO_TARGET_DIR"]).resolve() / "clocks-k"
work.mkdir(parents=True, exist_ok=True)
os.environ["TMPDIR"] = str(work)
laser = os.environ["LASER"]


def build(_rung, *cmd, expected=None):
    if expected is None:
        run(cmd, cwd=work).check_returncode()
        return
    result = run([*cmd, "--json"], cwd=work, text=True, stdout=-1)
    result.check_returncode()
    report = json.loads(result.stdout)
    entry, = report["entries"]
    assert report["test_report_version"] == 2 and report["ok"] and not report["entry_errors"]
    assert entry["status"] == "complete" and entry["path"] == cmd[2]
    assert not report["failed"] and expected == report["passed"] == len(entry["tests"])
    print(cmd[2], expected, "passed", flush=True)


run([sys.executable, "-B", "oracle/vendor.py"]).check_returncode()
(work/"clocks.lsrk").write_text(dispatch(source(), work))
shutil.copyfile("../types.lsrk", work/"types.lsrk")
build(1, laser, "build", "clocks.lsrk", "--release", "--lean", "--emit-abi", "abi",
      "--static-lib", "abi/libclocks.a")
build_owners(work, build, laser)
print("Libraries in", work/"abi")
