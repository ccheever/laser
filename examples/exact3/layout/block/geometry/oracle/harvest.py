"""Run the original functions and collect pure results outside the process."""
from collections import Counter
import mmap
from pathlib import Path
import re
import struct
import subprocess
import sys

sys.path.append("oracle")
from run import tmp, workspace, commands
from overlay import install


def extract(log):
    with log.open("rb") as f, mmap.mmap(f.fileno(),0,access=mmap.ACCESS_READ) as data:
        rows={m[1] for m in re.finditer(rb"LBG1(.{112})LBG!",data,re.S)}
        results=re.findall(rb"test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored",data)
        counts=dict(zip(["passed","failed","ignored"],[sum(map(int,x)) for x in zip(*results)]))
        assert counts["passed"]==193 and counts["failed"]==0,counts
    assert len({r[:64] for r in rows})==len(rows)
    by=Counter(row[0] for row in rows)
    assert sorted(by)==list(range(1,22))
    print(len(rows),by)
    packed=b"".join(sorted(rows))
    (tmp/"geometry.bin").write_bytes(packed)
    return counts,by,packed


def record():
    path=workspace("reference")
    install(path,True)
    args=["cargo","test","--offline","--locked","--target-dir",str(tmp/"target-reference"),
          "-p","exact-layout-block","--no-fail-fast","--","--nocapture","--test-threads=1"]
    commands.append('(cd "$TMPDIR/reference" && '+" ".join(args).replace(str(tmp),"$TMPDIR")+")")
    log=tmp/"reference-block.log"
    with log.open("wb") as dst:
        subprocess.run(args,cwd=path,stdout=dst,check=True)
    return extract(log)


if __name__=="__main__":
    record()
