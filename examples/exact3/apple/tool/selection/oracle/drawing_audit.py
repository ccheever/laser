"""Exhaust the drawing state machine against its own recorded Rust traces."""
from collections import Counter
import csv
import json
import os
import re
from pathlib import Path
import subprocess
import sys
import tempfile

work = Path(os.environ["AT_WORK"]).resolve() / "selection"
folder = work / "drawing-audit"
name = "drawing.lsrk"


def progress_copy(source):
    # Every pass consumes at least one input byte, including the final
    # incomplete scalar. Expose a second, counted copy for that invariant.
    start = source.index("fn at_selection_stderr_bytes(")
    end = source.index("\n\treturn size", start) + len("\n\treturn size")
    check = source[start:end].replace("at_selection_stderr_bytes", "at_draw_progress")
    check, count = re.subn(r"\n\t(while [^\n]+:)", lambda m:
        "\n\tvar left: u32=raw.len\n\t" + m[1] +
        "\n\t\tif left==0: return -1\n\t\tleft-=1", check)
    if count != 1:
        raise ValueError("cannot count progress")
    return source + "\n@export_abi\npub " + check + "\n"


def trial():
    source = (folder/"before").read_text() + Path(name).read_text() + (folder/"after").read_text()
    Path("trial.lsrk").write_text(progress_copy(source))
    Path("cache").mkdir()
    env = dict(os.environ, LASER_CACHE_DIR=str(Path.cwd()/"cache"))
    build = subprocess.run([env["LASER"], "build", "trial.lsrk", "--release", "--lean",
                            "--static-lib", "trial.a", "--emit-abi", "abi"],
                           env=env, text=True, capture_output=True)
    if build.returncode:
        if "LSR" not in build.stderr + build.stdout and "trial.lsrk: K line " not in build.stderr + build.stdout:
            raise RuntimeError(build.stderr + build.stdout)
        return 1
    subprocess.run(["cc", folder/"drawing.o", "trial.a", "-lm", "-o", "trial"], check=True)
    return subprocess.run(["./trial"], timeout=10).returncode


def prepare():
    import partition
    import replay
    import fetch_tests
    folder.mkdir(exist_ok=True)
    (folder/"error").unlink(missing_ok=True)
    _, unit = partition.split(replay.source(), Path(name))
    before, after = unit.split(Path(name).read_text())
    (folder/"before").write_text(before)
    (folder/"after").write_text(after)
    cases = [r for r in replay.rows() if r.keys() & {"fetch_calls", "publish", "published"}]
    lines = ['#include "selection.h"', '#include <string.h>', 'int main(void){int64_t end;']
    lines.insert(2, "uint32_t laser_at_draw_progress(LaserSliceU8, int64_t*);")
    for row in cases:
        if row.get("status") == 3 and "fetch_calls" in row:
            raw = bytes.fromhex(row["payload"])
            n = len(row["answer"]["Err"].encode())
            lines.append(f'if(laser_at_draw_progress((LaserSliceU8){{(const uint8_t*){fetch_tests.c_bytes(raw)},{len(raw)}}},&end)||end!={n})return 1;')
    for row in cases:
        lines.extend(fetch_tests.comparison(row))
    lines.append("return 0;}")
    (folder/"drawing.c").write_text("\n".join(lines))
    subprocess.run(["cc", "-I", work/"abi", "-c", "drawing.c", "-o", "drawing.o"],
                   cwd=folder, check=True)
    return len(cases)


def run():
    total = prepare()
    out = folder/"result.tsv"
    out.unlink(missing_ok=True)
    with tempfile.TemporaryDirectory(dir=folder) as tmp:
        (Path(tmp)/name).write_bytes(Path(name).read_bytes())
        env = dict(os.environ, DRAWING_TEST=str(Path(__file__).resolve()))
        cmd = ["kmutate", name, "--root", ".", "--jobs", "1", "--max", "1000", "--seed", "1",
               "--out", str(out), "--run", 'if [ -n "$LANE_ROOT" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B "$DRAWING_TEST" trial']
        proc = subprocess.run(cmd, env=env, cwd=tmp)
    rows = list(csv.DictReader(out.read_text().splitlines(), delimiter="\t", quoting=csv.QUOTE_NONE))
    if proc.returncode not in (0, 1) or not 0 < len(rows) < 1000 or (folder/"error").exists():
        raise RuntimeError("invalid drawing run")
    def key(row):
        return tuple(row[k] for k in ("line", "was", "became"))
    reasons = csv.DictReader(Path("mutation-survivors.tsv").read_text().splitlines(), delimiter="\t",
                             quoting=csv.QUOTE_NONE)
    documented = Counter(key(r) for r in reasons if r["file"] == "selection/"+name and r["reason"])
    survivors = [row for row in rows if row["result"] != "refused"]
    if any(row["result"] != "SURVIVED" for row in survivors) or Counter(map(key,survivors)) != documented:
        raise RuntimeError(survivors)
    result = dict(command="python3 -B oracle/drawing_audit.py", vectors=total,
                  attempted=len(rows), refused=len(rows)-len(survivors), equivalent=len(survivors))
    (folder/"summary.json").write_text(json.dumps(result, indent=2)+"\n")
    return result


if __name__ == "__main__":
    if sys.argv[1:] == ["trial"]:
        try:
            sys.exit(trial())
        except Exception as exc:
            (folder/"error").write_text(repr(exc))
            raise
    print(run())
