"""Run just the timeline replay without compiling unrelated style groups."""
from pathlib import Path
import hashlib
import json
import os
import runpy
import shutil
import sys

here = Path("timelines/oracle")
sys.path.insert(0, "oracle")
import check as c
from schema import prepare_generator

runner = runpy.run_path(str(here / "run.py"))


def workspace(name):
    dest = c.work / name
    if dest.exists():
        shutil.rmtree(dest)
    dest = c.workspace(name)
    prepare_generator(dest)
    examples = dest / "kernel/style/examples"
    for src, dst in [("examples.rs", "timelines.rs"), ("reference.inc", "timelines_reference.inc"),
                     ("cases.txt", "timelines_cases.inc")]:
        shutil.copy(here / src, examples / dst)
    return dest


def replay():
    report = c.report
    report["compiler_pin"] = c.run("git", "rev-parse", "--verify", os.environ["K_PIN"]+"^{commit}").strip()
    report["rustc"] = c.run("rustc", "--version").strip()
    assert report["rustc"].split()[1] == os.environ["RUSTUP_TOOLCHAIN"] and report["rust_pin"]
    workspace("stock")
    data = c.cargo("stock", "run", "--jobs=1", "-p", "exact-kernel-style", "--example", "timelines")
    assert data and data == (here / "vectors.txt").read_text()
    body = runner["code"]()
    path = c.work / "timelines.lsrk"
    path.write_text(body)
    c.stage = report["rung1"]
    c.stage["sha256"] = hashlib.sha256(body.encode()).hexdigest()
    c.verify(path, "native64")
    c.stage = report["rung2"]
    path = c.work / "timelines_replay.lsrk"
    path.write_text(body+"\n"+runner["tests"]())
    result = json.loads(c.run(c.laser, "test", path, "--json"))
    assert result["ok"] and result["arms"] == c.arms
    c.stage.update(vectors=len(data.splitlines()), passed=result["passed"], arms=c.arms)
    print(c.stage, flush=True)


if __name__ == "__main__":
    try:
        replay()
    except Exception as exc:
        c.report["failures"].append(str(exc))
        raise
    finally:
        (here.parent / "slice.json").write_text(json.dumps(c.report, indent=2)+"\n")
