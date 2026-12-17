"""Darwin build and single-entry link costs. Run after study.py."""
import csv
import json
import os
from pathlib import Path
import re
import subprocess
import sys
from time import monotonic

from study import LEAF, GROUP, PAIR, run, replay

HOST = """#include "words.h"
int main(void) {
    uint64_t w[4]={1,2,3,4}, n=0;
    return trial_length((LaserSliceU64){w,4}, &n) || n!=5;
}
"""


def link(d, strip):
    (d/"host.c").write_text(HOST)
    exe = d/("stripped" if strip else "full")
    m = exe.with_suffix(".map")
    run("clang", "-O3", "-I", d, d/"host.c", d/"lib.a", "-Wl,-map,"+str(m),
        *(["-Wl,-dead_strip"] if strip else []), "-o", exe)
    run(exe)
    text = int(re.search(r"\s__text\s+([0-9a-f]+)\s",run("llvm-objdump","-h",exe))[1],16)
    members = [line.split("(")[-1].rstrip(")") for line in m.read_text().splitlines()
               if "lib.a(" in line]
    assert members
    return text, "+".join(members)


def build(source, d, flags):
    log = d.with_suffix(".stats")
    args = [replay.LASER, "build", source, "--release", "--symbol-prefix", "trial_",
            *replay.ROOT, *flags, "--emit-abi", d, "--static-lib", d/"lib.a", "--json"]
    start = monotonic()
    info = json.loads(run("/usr/bin/time","-l","-o",log,*args))
    ms = round((monotonic()-start)*1000)
    rss = int(re.search(r"(\d+)\s+maximum resident set size",log.read_text())[1])
    assert info["selected"] == ["words.count"] and not info["linked_verified"]
    return ms, rss, (d/"lib.a").stat().st_size, *link(d,False), *link(d,True)


def tool_refusal(source, base):
    tool = base/"llvm-link"
    tool.write_text("#!/bin/sh\necho unavailable >&2\nexit 1\n")
    tool.chmod(0o755)
    d = base/"failed"
    res = subprocess.run([replay.LASER, "build", source, "--release", "--portable-blocks", *GROUP,
                          "--emit-abi", d, "--static-lib", d/"lib.a", "--json"],
                         env=dict(os.environ, PATH=f"{base}:"+os.environ["PATH"]),
                         capture_output=True)
    assert res.returncode and b"unavailable" in res.stdout+res.stderr and not d.exists(), res


def main(work):
    source = work/"root/request.lsrk"
    base = work/"cost"
    base.mkdir()
    tool_refusal(source, base)
    builds = [("base", []), ("separate", PAIR),
              ("partial", [*PAIR, "--codegen-group","request,words"]),
              ("group", GROUP), ("all", [*PAIR, *GROUP]),
              ("demand", [*PAIR, *GROUP, "--require-object-leaf", LEAF+",request.process"])]
    rows = csv.writer(sys.stdout, lineterminator="\n")
    rows.writerow(["trial","build","ms","rss","archive","text","loaded","stripped_text","stripped_loaded"])
    for i in range(2):
        for tag, flags in builds[::1-2*i]:
            rows.writerow([i,tag,*build(source,base/f"{tag}{i}",flags)])
            sys.stdout.flush()


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
