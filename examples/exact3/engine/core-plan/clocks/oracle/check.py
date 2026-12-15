import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys

root = Path.cwd()
work = Path(os.environ["TMPDIR"]).resolve()
rust = Path(os.environ["RUST_TREE"]).resolve()
src = rust / "engine/core-plan/src"
laser = os.environ["LASER"]
pin = Path(os.environ.get("KPORT", Path(laser).resolve().parents[4]))
ev = dict(host=platform.platform(), rustc=subprocess.check_output(["rustc", "--version"], text=True).strip(),
          compiler=(pin/"compiler-pin").read_text().strip(),
          compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
          exact3=os.environ["EXACT3_PIN"], rungs={"1": [], "2": [], "3": []})


def run(rung, *cmd, cwd=work, refuse=False, **info):
    print(*cmd, flush=True)
    proc = subprocess.run(cmd, cwd=cwd, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    log = proc.stdout
    desc = " ".join(map(str, cmd)).replace(laser, "$LASER").replace(str(root), "$PORT").replace(str(work), "$BUILD")
    item = dict(command=desc, exit=proc.returncode, **info)
    ev["rungs"][str(rung)].append(item)
    match = re.search(r'(\d+)/(\d+) (?:sites Lean-certified|CheckIr sites approved)', log)
    if match:
        item.update(approved=int(match[1]), residual=int(match[2])-int(match[1]))
    match = re.search(r'(\d+)/(\d+) passed', log)
    if match:
        item.update(passed=int(match[1]), total=int(match[2]))
        print(match[0])
    if refuse:
        item["refused"] = bool(proc.returncode and match and int(match[1]) < int(match[2]))
    if (refuse and not item["refused"]) or (not refuse and proc.returncode):
        print(log[-3000:])
        raise RuntimeError(desc)
    return log


def harness():
    original = (src/"state/timers.rs").read_text()
    start = original.index("pub(super) fn virtual_frame")
    end = original.index("\n}", start)+2
    (work/"frames.rs").write_text("mod timers {\n"+original[start:end]+"\n"+Path("oracle/frames.rs").read_text()+"}\n")
    run(2, "rustc", "--test", "frames.rs", "-o", "frames")
    data = run(2, "./frames", "--nocapture")
    return "".join(s[6:]+"\n" for s in data.splitlines() if s.startswith("CLOCK "))


def replay(data):
    lines = ["pub fn test_cp_clocks_frames() -> bool:"]
    for row in data.splitlines():
        _, base, k, v = row.split()
        lines.append(f"\tif f64_to_bits(cp_clocks_virtual_frame(base: f64_from_bits({base}), k: {k}))!={v}: return false")
    return "\n".join(lines+["\treturn true", ""])


def main():
    data = harness()
    if sys.argv[1:] == ["record"]:
        Path("oracle/vectors.tsv").write_text(data)
    assert data == Path("oracle/vectors.tsv").read_text()
    impl = Path("../types.lsrk").read_text()+Path("timers.lsrk").read_text()
    tests = replay(data)
    (work/"clocks.lsrk").write_text(impl)
    run(1, laser, "verify", "clocks.lsrk", "--lean")
    (work/"replay.lsrk").write_text(impl+tests)
    run(2, laser, "test", "replay.lsrk", vectors=len(data.splitlines()))
    (work/"mut.lsrk").write_text(impl.replace("*1000.0/60.0", "*(1000.0/60.0)")+tests)
    run(2, laser, "test", "mut.lsrk", refuse=True, seed="divide first")
    Path("evidence.json").write_text(json.dumps(ev, indent=2)+"\n")


main()
