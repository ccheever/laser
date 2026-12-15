from collections import Counter
import hashlib
import json
import lzma
import struct
from pathlib import Path
from build import geo, tmp, join, laser, run
from replay import execute
from sizing_check import sources, tests
from measure import collect
from frame_overlay import frame as install
from vertical_check import files as vertical_files

files=[*vertical_files[:-1],"vendor/layout/api/core/budget.lsrk","vendor/layout/api/graph/payload.lsrk",
       "geometry/intrinsics.lsrk","geometry/empty.lsrk","geometry/oracle/sizing.lsrk",
       "geometry/oracle/values.lsrk","geometry/oracle/frame.lsrk"]


def frame_rows(data):
    p=0
    while p<len(data):
        n=struct.unpack_from("<I",data,p)[0]+104
        assert n>=136 and p+n<=len(data)
        yield data[p:p+n]
        p+=n


def replay(source,rows,label):
    code,n=tests(rows)
    return execute(label,source+code.replace("lb_metric_check","lb_frame_check"),n)


def check_frame(regenerate=True):
    if regenerate: collect(install,"frame",b"LBF",100)
    data=(tmp/"frame.bin").read_bytes()
    assert data==lzma.decompress(Path("geometry/oracle/frame.bin.xz").read_bytes())
    rows=list(frame_rows(data))
    source=join(files)
    report={"distinct":len(rows),"sha256":hashlib.sha256(data).hexdigest(),
            "diagnostics":dict(Counter(row[-100] for row in rows)),
            "by_tag":dict(sorted(Counter(row[4] for row in rows).items()))}
    assert set(report["by_tag"])==set(range(5))
    print(report,flush=True)
    path=geo/"frameops.lsrk"
    path.write_text(source)
    for target in ("native64","wasm32"):
        info=json.loads(run(laser,"verify",path,"--target="+target,"--lean","--json"))
        assert info["ok"] and info["lean_certify_ok"]
        report[target]={"approved":info["lean_approved_sites"],"total":info["lean_total_sites"]}
    for arm,flags in (("release",[]),("forced",["--force-all-checks"])):
        wasm=geo/("frameops_"+arm+".wasm")
        info=json.loads(run(laser,"build",path,"--target=wasm32","--release","--lean",*flags,"-o",wasm,"--json"))
        assert info["ok"]
        run("node","geometry/oracle/metrics.mjs",wasm,tmp/"frame.bin","frame")
        report[arm]={key:info[key] for key in ["lean_approved","lean_total","wasm_bytes","checks_emitted"]}
    report["length_boundaries"]=execute("calc_bound",join(sources)+Path("geometry/oracle/length_private.lsrk").read_text(),1)
    report["publication"]=execute("frameprivate",source+Path("geometry/oracle/frame_private.lsrk").read_text(),1)
    report["tests"]=[replay(source,rows[p:p+5000],"frameops"+str(p)) for p in range(0,len(rows),5000)]
    return report


if __name__=="__main__":
    print(check_frame(False))
