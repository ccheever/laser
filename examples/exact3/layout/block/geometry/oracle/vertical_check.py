import hashlib
import json
import struct
import lzma
from collections import Counter
from pathlib import Path
from build import tmp, geo, join, laser, run
from sizing_check import sources,tests
from replay import execute
from vertical_collect import collect

files=[*sources[:-1],"vendor/layout/api/graph/lifetime.lsrk","vendor/layout/api/core/pages.lsrk",
       "vendor/layout/api/graph/values.lsrk","vendor/layout/api/views/scroll.lsrk","geometry/vertical.lsrk"]


def split(data):
    p=0
    while p<len(data):
        n=8+4*sum(struct.unpack_from("<2I",data,p))
        assert n>=12 and p+n<=len(data)
        yield data[p:p+n]
        p+=n


def check_vertical(regenerate=True):
    report={}
    if regenerate: report["stock_with_extra"]=collect()
    data=(tmp/"vertical.bin").read_bytes()
    assert data==lzma.decompress(Path("geometry/oracle/vertical.bin.xz").read_bytes())
    cases=list(split(data))
    report.update(cases=len(cases),sha256=hashlib.sha256(data).hexdigest(),
                  operations=dict(Counter(c[8] for c in cases)))
    print(report,flush=True)
    source=join(files)
    path=geo/"vertical.lsrk"
    path.write_text(source)
    for target in ("native64","wasm32"):
        info=json.loads(run(laser,"verify",path,"--target="+target,"--lean","--json"))
        assert info["ok"] and info["lean_certify_ok"]
        report[target]={"approved":info["lean_approved_sites"],"total":info["lean_total_sites"]}
    for arm,flags in (("release",[]),("forced",["--force-all-checks"])):
        wasm=geo/("vertical_"+arm+".wasm")
        info=json.loads(run(laser,"build",path,"--target=wasm32","--release","--lean",*flags,"-o",wasm,"--json"))
        assert info["ok"]
        run("node","geometry/oracle/vertical.mjs",wasm,tmp/"vertical.bin")
        report[arm]={key:info[key] for key in ["lean_approved","lean_total","wasm_bytes","checks_emitted"]}
    code,n=tests(cases)
    compiled=source+Path("geometry/oracle/vertical_private.lsrk").read_text()+code.replace("lb_metric_check","lb_vertical_check")
    report["tests"]=execute("verticaltest",compiled,n)
    return report


if __name__=="__main__":
    print(check_vertical(False))
