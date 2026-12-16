"""Replay only inputs that cross a window. No Cargo or host build for a fault."""
from pathlib import Path
import json
import os
import shutil
import struct
import subprocess
import sys
import tempfile

ROOT = Path.cwd()
WORK = Path(os.environ["TMPDIR"])
MEDIA = ROOT / "media"
FILES = ["media/window.lsrk", "media/tails.lsrk", "media/vendor/num/utf8.lsrk",
         "media/vendor/schema/common.lsrk", "vendor/scene/bytes.lsrk", "vendor/base/text.lsrk",
         "media/oracle/vectors.txt", "media/oracle/window_cases.lsrk",
         "media/oracle/window_check.py", "oracle/group.js"]


def source(work):
    shutil.copyfile("vendor/base/text.lsrk", work / "text.lsrk")
    src = 'from "text.lsrk" import base_validate\n'
    src += Path("vendor/scene/bytes.lsrk").read_text()
    src += Path("media/vendor/num/utf8.lsrk").read_text()
    src += next(line for line in Path("media/vendor/schema/common.lsrk").read_text().splitlines()
                if line.startswith("const SC_NONE:")) + "\n"
    src += Path("media/tails.lsrk").read_text().split("// The first three words")[0]
    src += Path("media/window.lsrk").read_text()
    data = bytearray()
    count = 0
    for line in Path("media/oracle/vectors.txt").read_text().splitlines():
        tag, raw, expected = line.split()
        if int(tag) > 3:
            continue
        x, y = [bytes.fromhex(v) if v not in ("!", "-") else b"" for v in (raw, expected)]
        data.extend(struct.pack("<III", int(tag), len(x), len(y)) + x + y)
        count += 1
    assert count
    src += '\nconst AH_WINDOWS: Slice[u8]=b"' + "".join(f"\\x{b:02x}" for b in data) + '"\n'
    (work / "window.lsrk").write_text(src + Path("media/oracle/window_cases.lsrk").read_text())
    return count


def run(stage):
    work = Path(os.environ.get("KMUTATE_ROOT", WORK)) / "window-check"
    work.mkdir(exist_ok=True)
    count = source(work)
    commands = []
    def execute(args):
        commands.append(" ".join(args))
        cmd = [s.replace("$LASER", os.environ["LASER"]).replace("$ROOT", str(ROOT)) for s in args]
        return subprocess.check_output(cmd, cwd=work, text=True, timeout=10 if cmd[0] == "node" else 60)
    result = dict(vectors=count, commands=commands)
    if stage != "slow":
        execute(["$LASER", "build", "window.lsrk", "--target=wasm32", "--dev", "--lean",
                 "-o", "cases.wasm"])
        execute(["node", "$ROOT/oracle/group.js", "window", "all"])
    if stage != "fast":
        raw = execute(["$LASER", "test", "window.lsrk", "--pilot-fuel", "200000000", "--json"])
        test = json.loads(raw)
        assert test["ok"] and len(test["entries"]) == 1
        entry, = test["entries"]
        assert entry["status"] == "complete" and entry["path"] == "window.lsrk"
        assert test["passed"] == len(entry["tests"]) > 0
        result.update(arms=3, tests=test["passed"])
    if stage == "full":
        (work / "result.json").write_text(json.dumps(result, indent=2) + "\n")
        print(result, flush=True)


def sweep():
    with tempfile.TemporaryDirectory(dir=WORK) as tmp:
        for name in FILES:
            dest = Path(tmp) / name
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(name, dest)
        dst = WORK / "window.tsv"
        dst.unlink(missing_ok=True)
        cmd = ["kmutate", "media/window.lsrk", "--root", ".", "--fast",
               "python3 media/oracle/window_check.py fast", "--run",
               "python3 media/oracle/window_check.py slow", "--max", "40", "--jobs", "2",
               "--timeout", "70", "--out", str(dst)]
        subprocess.run(cmd, check=True, cwd=tmp)
        shutil.copyfile(dst, MEDIA / "oracle/window.tsv")


if __name__ == "__main__":
    if sys.argv[1] == "sweep":
        sweep()
    else:
        run(sys.argv[1])
