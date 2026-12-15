import re
import struct
from build import tmp, run
from run import workspace
from trim_overlay import trim


def collect():
    work=workspace("reference")
    trim(work, True)
    data=run("cargo","test","--offline","--locked","--target-dir",tmp/"target-reference",
             "-p","exact-layout-block","--lib","--test","features","trim","--","--nocapture","--test-threads=1",cwd=work)
    results=re.findall(rb"test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored",data)
    counts=dict(zip(["passed","failed","ignored"],[sum(map(int,x)) for x in zip(*results)]))
    assert counts["passed"]>=3 and counts["failed"]==0,counts
    items=[]
    pos=0
    while (pos:=data.find(b"LBT1",pos))!=-1:
        pos+=4
        n=struct.unpack_from("<I",data,pos)[0]
        assert data[pos+n:pos+n+4]==b"LBT!"
        items.append(data[pos:pos+n])
        pos+=n+4
    assert len(items)==914, (counts,len(items))
    print("trim",counts,len(items),flush=True)
    (tmp/"trim.bin").write_bytes(b"".join(items))
    return counts


if __name__=="__main__":
    collect()
