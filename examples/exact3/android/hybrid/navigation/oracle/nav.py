"""Harvest direct field-independent navigation calls from the pinned test bodies."""
import os
from pathlib import Path
import sys
import struct
import shutil
import subprocess
import json

ROOT = Path(__file__).resolve().parents[2]
NAV = ROOT / "navigation"
ORACLE = NAV / "oracle"
sys.path.insert(0,str(ROOT / "oracle"))
os.chdir(ROOT)
import check as c
import integration
import combined

WORK = c.WORK / "navigation"


def harvest():
    tree = c.workspace()
    pkg = tree / "android/hybrid"
    path = WORK / "trace.txt"
    path.unlink(missing_ok=True)
    capture = (ORACLE / "marshal.rs").read_text() + (ORACLE / "capture.rs").read_text()
    # Only switch test imports. Every wrapper forwards to the pinned body.
    (pkg / "src/nav_capture.rs").write_text("use crate::entries_delta as original;\n"+capture+(ORACLE/"boundaries.rs").read_text())
    with (pkg/"src/lib.rs").open("a") as out:
        out.write("\n#[cfg(test)] mod nav_capture;\n")
    win = pkg / "src/window.rs"
    assert win.read_text().count("use crate::entries_delta::{") == 1
    win.write_text(win.read_text().replace("use crate::entries_delta::{","use crate::nav_capture::{"))
    for rel in ("predictive_back/main.rs","predictive_back/incoming.rs","wire/tab_back.rs","regressions_1241.rs"):
        f = pkg / "tests" / rel
        text = f.read_text().replace("exact_android::entries_delta::","crate::nav_capture::")
        if rel in ("predictive_back/main.rs","regressions_1241.rs"):
            text += "\nmod nav_capture { use exact_android::entries_delta as original;\n"+capture+"}\n"
        f.write_text(text)
    cmd = ["cargo","test","--offline","--locked","-p","exact-android",*c.FEATURES,"--lib",
           "--test","predictive_back","--test","regressions_1241","--test","tab_bar","--no-fail-fast"]
    env = dict(os.environ,RUSTFLAGS=c.FLAGS,RUST_TEST_THREADS="1",AH_NAV_LOG=str(path))
    counts = integration.suite(tree,cmd,env,WORK/"capture.log")
    return path.read_text(),counts


def graph():
    WORK.mkdir(exist_ok=True, parents=True)
    (WORK/"abi").mkdir(exist_ok=True)
    return combined.joined(WORK, ["navigation"])


def replay(text):
    buf = bytearray()
    for line in text.splitlines():
        items = line.split()
        chunks = [c.unhex(x) for x in items[5:]]
        row = struct.pack("<4IQ5I",*map(int,items[:5]),*map(len,chunks))+b"".join(chunks)
        buf.extend(struct.pack("<I",len(row))+row)
    graph()
    program = (WORK/"hybrid.lsrk").read_text()
    program += c.literal("NAV_DATA",buf)+(ORACLE/"replay.lsrk").read_text()
    (WORK/"replay.lsrk").write_text(program)
    out=c.run([c.LASER,"test","replay.lsrk"],WORK)
    print(out,flush=True)
    return program


def main():
    mode = sys.argv[1] if len(sys.argv)>1 else "check"
    graph()
    path = ORACLE / "vectors.txt"
    if mode == "replay":
        replay(path.read_text())
        return
    data,counts=harvest()
    if data != path.read_text():
        raise SystemExit("inspect navigation/trace.txt for changed Rust vectors")
    replay(data)
    print(len(data.splitlines()),counts)


if __name__=="__main__":
    main()
