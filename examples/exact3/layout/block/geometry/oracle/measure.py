import sys, os, struct, mmap, re, subprocess
from pathlib import Path
sys.path.append("oracle")
from run import tmp, workspace, commands
from metric_overlay import metrics


def collect():
    work=workspace("reference")
    metrics(work, True)
    args=["cargo","test","--offline","--locked","--target-dir",str(tmp/"target-reference"),
          "-p","exact-layout-block","--no-fail-fast","--","--nocapture","--test-threads=1"]
    commands.append('(cd "$TMPDIR/reference" && '+" ".join(args).replace(str(tmp),"$TMPDIR")+")")
    log=tmp/"metrics.log"
    with log.open("wb") as dst:
        subprocess.run(args,cwd=work,stdout=dst,check=True)
    with log.open("rb") as f, mmap.mmap(f.fileno(),0,access=mmap.ACCESS_READ) as data:
        rows=set()
        pos=0
        while (pos:=data.find(b"LBS1",pos))!=-1:
            pos+=4
            n=struct.unpack_from("<I",data,pos)[0]
            end=pos+n+88
            assert data[end:end+4]==b"LBS!"
            rows.add(data[pos:end])
            pos=end+4
        results=re.findall(rb"test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored",data)
        counts=dict(zip(["passed","failed","ignored"],[sum(map(int,x)) for x in zip(*results)]))
        assert counts["passed"]==193 and counts["failed"]==0,counts
    assert len({r[:-84] for r in rows})==len(rows)
    print(len(rows),sum(map(len,rows)),counts,flush=True)
    (tmp/"metrics.bin").write_bytes(b"".join(sorted(rows)))
    return rows


if __name__=="__main__":
    collect()
