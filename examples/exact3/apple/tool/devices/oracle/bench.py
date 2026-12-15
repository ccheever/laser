import json
import os
from pathlib import Path
import shutil
import subprocess
import sys


def measure(work, rust, run):
    module = (rust/"apple/tool/src/interactive.rs").read_text()
    start = module.index("pub fn parse_launch_pid")
    (work/"reference_pid.rs").write_text(module[start:module.index("\n}",start)+2])
    rows = map(json.loads, Path("oracle/vectors.jsonl").read_text().rstrip("\n").split("\n"))
    inputs = [row[1] for row in rows if row[0] == "pid"]
    def string(s):
        return '"' + ''.join(f'\\u{{{ord(c):x}}}' for c in s) + '"'
    (work/"corpus.rs").write_text("[" + ", ".join(map(string,inputs)) + "]")
    shutil.copyfile(work/"abi/devices.rs",work/"devices.rs")
    shutil.copyfile("oracle/bench.rs",work/"bench.rs")
    run(["rustc","--edition=2021","-O","bench.rs","-L.","-lstatic=devices","-o","measure"])
    pairs = []
    sums = set()
    for i in range(6):
        pair = {}
        for side in (["rust","k"] if i%2 == 0 else ["k","rust"]):
            child = subprocess.Popen(["./measure",side],cwd=work,stdout=subprocess.PIPE,text=True)
            output = child.stdout.read()
            _,status,usage = os.wait4(child.pid,0)
            child.returncode = os.waitstatus_to_exitcode(status)
            assert child.returncode == 0
            ns,checksum = map(int,output.split())
            sums.add(checksum)
            pair[side] = dict(ns=ns, peak_bytes=usage.ru_maxrss*(1 if sys.platform=="darwin" else 1024))
        pairs.append(pair)
        print(pair,flush=True)
    assert len(sums)==1
    return dict(workload="parse_launch_pid", calls=10000*len(inputs), checksum=sums.pop(), samples=pairs)
