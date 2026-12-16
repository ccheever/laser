"""Exercise private physical registers in real Clang callers on Darwin Arm64."""
import json
import platform
import re
import shutil
import subprocess
import tempfile
from pathlib import Path

from compare import HERE, linked, output
from domain import assemble

LASER = HERE.parents[1] / "target/release/laser"
SITES = {"combine": "difference", "repeated": "difference", "choose": "lower",
         "sample": "last_byte", "head": "first_byte", "retain": "unchanged",
         "legacy": "select"}


def inspect(source):
    requests = {}
    for caller, name in SITES.items():
        req = json.loads(output(LASER, "query", "machine", source, name, "--json"))
        # Ask LLVM to encode the requested text, independent of K's register map.
        line = source.read_text().split(f"fn {name}(", 1)[1].splitlines()[1]
        expected = list(assemble(re.findall(r'"([^"]+)"', line)))
        if (not expected or not req["inline_requested"] or req["scope"] != "block"
                or expected != [x["expected_word"] for x in req["code"]]):
            raise ValueError(f"{name} requested words differ")
        requests[caller] = req
    return requests


def run(work, mode):
    src = work / "placement.lsrk"
    body = (HERE / src.name).read_text()
    if mode == "wrong":
        body = (body.replace("sub x6, x12, x15", "sub x6, x15, x12")
                .replace("x2, lo", "x2, hs").replace(".b[15]", ".b[14]"))
    src.write_text(body)
    requests = inspect(src)
    flag = "--asm" if mode == "trusted" else "--check-asm"
    if mode == "proved":
        work = work / "bundle"
        flag = "--prove-asm"
    archive = work / "libplacement.a"
    report = json.loads(output(LASER, "build", src, "--release", flag, "--emit-abi", work,
                               "--static-lib", archive, "--json"))
    selected = ({s["function"] for s in report["assembly"]["selections"]} if mode == "proved"
                else set(report["assembly"]["functions"]))
    if selected != set(SITES.values()):
        raise ValueError("unexpected native selection")
    shutil.copyfile(HERE / "placement_oracle.rs", work / "main.rs")
    exe = work / "run"
    for level in ("release", "-O0", "-O2"):
        if level != "release":
            archive.unlink()
            subprocess.run(["clang", level, "-c", "placement.c"], cwd=work, check=True)
            subprocess.run(["ar", "rcs", archive, "placement.o"], cwd=work, check=True)
        subprocess.run(["rustc", "--edition=2024", "-O", "-L", ".", "-l", "static=placement",
                        "main.rs", "-o", exe], cwd=work, check=True)
        print(mode, level)
        exported = set(re.findall(r"\b_laser_(\w+)$", output("nm", "-gU", exe), re.M))
        if set(SITES.values()) & exported or not set(SITES) <= exported:
            raise ValueError(f"unexpected public boundary: {exported}")
        linked(exe, requests, trusted=mode in ("trusted", "proved") and level == "release")
        subprocess.run([exe, mode], check=True)


if __name__ == "__main__":
    if platform.system() != "Darwin" or platform.machine() != "arm64":
        raise SystemExit("requires Darwin arm64 and LLVM tools")
    subprocess.run([LASER, "test", HERE / "placement.lsrk"], check=True)
    for selection in ("trusted", "differential", "wrong", "proved"):
        with tempfile.TemporaryDirectory(prefix="laser-placement-") as wd:
            run(Path(wd), selection)
