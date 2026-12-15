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
from value_overlay import values as install

files=[*sources,"geometry/oracle/values.lsrk"]


def values(data):
    p=0
    while p<len(data):
        n=struct.unpack_from("<I",data,p)[0]+88
        assert n>=180 and p+n<=len(data)
        yield data[p:p+n]
        p+=n


def replay(source,rows,label):
    code,n=tests(rows)
    return execute(label,source+code.replace("lb_metric_check","lb_value_check"),n)


def check_values(regenerate=True):
    if regenerate: collect(install,"values",b"LBV")
    data=(tmp/"values.bin").read_bytes()
    assert data==lzma.decompress(Path("geometry/oracle/values.bin.xz").read_bytes())
    rows=list(values(data))
    source=join(files)
    report={"distinct":len(rows),"sha256":hashlib.sha256(data).hexdigest(),
            "diagnostics":dict(Counter(row[-84] for row in rows)),
            "by_tag":dict(sorted(Counter(row[4] for row in rows).items()))}
    assert set(report["by_tag"])==set(range(1,14))
    print(report,flush=True)
    path=geo/"valueops.lsrk"
    path.write_text(source)
    for target in ("native64","wasm32"):
        info=json.loads(run(laser,"verify",path,"--target="+target,"--lean","--json"))
        assert info["ok"] and info["lean_certify_ok"]
        report[target]={"approved":info["lean_approved_sites"],"total":info["lean_total_sites"]}
    for arm,flags in (("release",[]),("forced",["--force-all-checks"])):
        wasm=geo/("valueops_"+arm+".wasm")
        info=json.loads(run(laser,"build",path,"--target=wasm32","--release","--lean",*flags,"-o",wasm,"--json"))
        assert info["ok"]
        run("node","geometry/oracle/metrics.mjs",wasm,tmp/"values.bin","value")
        report[arm]={key:info[key] for key in ["lean_approved","lean_total","wasm_bytes","checks_emitted"]}
    report["tests"]=[replay(source,rows[p:p+15000],"valueops"+str(p)) for p in range(0,len(rows),15000)]
    return report


if __name__=="__main__":
    print(check_values(False))
