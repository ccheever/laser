import hashlib
import json
import struct
import lzma
from collections import Counter
from pathlib import Path
from build import tmp, geo, join, laser, run
from sizing_check import sources
from replay import execute
from trim_collect import collect
from trim_mutations import mutations

files=[*sources[:-1],"geometry/trim.lsrk","geometry/oracle/trim_check.lsrk"]


def split(data):
    p=0
    while p<len(data):
        n=struct.unpack_from("<I",data,p)[0]
        assert n>=516 and p+n<=len(data)
        yield data[p:p+n]
        p+=n


def tests(cases):
    batch=bytearray()
    code=[]
    def emit():
        literal="".join(f"\\x{b:02x}" for b in batch)
        code.append(f'pub fn test_lb_trim_{len(code)}() -> bool:\n\tfacets no_gc, fuel\n\treturn lb_trim_check(b"{literal}")\n')
        batch.clear()
    for case in cases:
        if batch and len(batch)+len(case)>24000:
            emit()
        batch.extend(case)
    if batch:
        emit()
    return "".join(code),len(code)


def protocol(cases):
    # The stock tree begins with an out-of-flow child then an empty child.
    case=next(c for c in cases if c[4]==0 and c[8]==4 and c[12]==0 and c[16]==3 and c[44]==6 and c[520+28]==2)
    rows=[]
    p=20
    for i in range(3):
        n=struct.unpack_from("<I",case,p)[0]
        rows.append('b"'+''.join(f"\\x{v:02x}" for v in case[p+4:p+4+n])+'"')
        p+=4+n
    call=f"lb_trim_retry(owner: {rows[0]},first: {rows[1]},later: {rows[2]})"
    return Path("geometry/oracle/trim_private.lsrk").read_text()+f"pub fn test_lb_trim_protocol() -> bool:\n\tfacets no_gc, fuel\n\treturn {call}\n"


def check_trim(regenerate=True):
    report={}
    if regenerate: report["stock_with_one_extra"]=collect()
    data=(tmp/"trim.bin").read_bytes()
    assert data==lzma.decompress(Path("geometry/oracle/trim.bin.xz").read_bytes())
    cases=list(split(data))
    headers=[struct.unpack_from("<5I",case) for case in cases]
    report.update(resolutions=len(cases),sha256=hashlib.sha256(data).hexdigest(),
                  visits=sum(t[2] for t in headers),edges=sum(t[4] for t in headers),
                  status=dict(Counter(t[3] for t in headers)))
    assert set(report["status"])=={0,2,3,4,5}
    print(report,flush=True)
    source=join(files)
    path=geo/"trimming.lsrk"
    path.write_text(source)
    for target in ("native64","wasm32"):
        info=json.loads(run(laser,"verify",path,"--target="+target,"--lean","--json"))
        assert info["ok"] and info["lean_certify_ok"]
        report[target]={"approved":info["lean_approved_sites"],"total":info["lean_total_sites"]}
    for arm,flags in (("release",[]),("forced",["--force-all-checks"])):
        wasm=geo/("trim_"+arm+".wasm")
        info=json.loads(run(laser,"build",path,"--target=wasm32","--release","--lean",*flags,"-o",wasm,"--json"))
        assert info["ok"]
        counts=run("node","geometry/oracle/trim.mjs",wasm,tmp/"trim.bin")
        report[arm]={key:info[key] for key in ["lean_approved","lean_total","wasm_bytes","checks_emitted"]}
        report[arm]["midwalk_retries"]=int(counts.split()[-1])
    code,n=tests(cases)
    private=protocol(cases)
    report["tests"]=execute("trim",source+code+private,n+1)
    report["mutations"]=mutations(source,cases,tests,private)
    return report


if __name__=="__main__":
    print(check_trim(False))
