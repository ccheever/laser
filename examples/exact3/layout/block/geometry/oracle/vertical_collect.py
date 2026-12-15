import re
import struct
from build import tmp, run
from run import workspace
from vertical_overlay import vertical


def collect():
    work=workspace("reference")
    vertical(work, True)
    data=run("cargo","test","--offline","--locked","--target-dir",tmp/"target-reference",
             "-p","exact-layout-block","--no-fail-fast","--","--nocapture","--test-threads=1",cwd=work)
    results=re.findall(rb"test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored",data)
    counts=dict(zip(["passed","failed","ignored"],[sum(map(int,x)) for x in zip(*results)]))
    assert counts["passed"]==193 and counts["failed"]==0,counts
    inputs=unpack(data)
    print("vertical",counts,len(inputs),flush=True)
    (tmp/"vertical.bin").write_bytes(b"".join(inputs))
    return counts


def unpack(data):
    items=[]
    pos=0
    while (pos:=data.find(b"LBY1",pos))!=-1:
        pos+=4
        n=8+4*sum(struct.unpack_from("<2I",data,pos))
        assert data[pos+n:pos+n+4]==b"LBY!"
        items.append(data[pos:pos+n])
        pos+=n+4
    assert len(items)>=1004, len(items)
    return items


if __name__=="__main__":
    collect()
