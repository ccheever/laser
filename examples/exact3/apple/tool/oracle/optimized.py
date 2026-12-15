"""Compile an independent Rust comparison against a scratch K archive."""
import json
import os
from pathlib import Path
import shutil
import subprocess

def optimized(name, library="at", subdir=""):
    work = Path(os.environ["AT_WORK"]).resolve()
    tree = work / "exact3"
    folder = work / subdir
    example = "at_" + name
    shutil.copyfile(f"oracle/{name}.rs", tree / f"apple/tool/examples/{example}.rs")
    args = ["cargo", "rustc", "--offline", "--locked", "-p", "exact-apple-tool",
            "--example", example, "--message-format=json", "--", "-C", "opt-level=3",
            "-C", "debug-assertions=no", "-C", "overflow-checks=no", "-L", f"native={folder}",
            "-l", f"static={library}"]
    result = subprocess.run(args, cwd=tree, capture_output=True, text=True)
    lines = [json.loads(line) for line in result.stdout.splitlines()]
    errors = [line["message"]["rendered"] for line in lines if line["reason"] == "compiler-message"]
    log = folder / (name + "-build.log")
    log.write_text(result.stderr + "\n".join(errors))
    if result.returncode:
        raise RuntimeError(log.read_text()[-3000:])
    binary, = [line["executable"] for line in lines if line.get("executable")
               and line["target"]["name"] == example]
    return " ".join(args).replace(str(work), "$AT_WORK"), binary
