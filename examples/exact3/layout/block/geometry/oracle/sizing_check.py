"""Rust Metrics construction, including authored percentage and calc words."""
from collections import Counter
import hashlib
import json
import lzma
import struct
from pathlib import Path
from build import compile_geo, geo, tmp, units, join, laser, run
from replay import execute
from measure import collect

sources=["vendor/layout/api/shared.lsrk",*units,
         "vendor/layout/api/core/types.lsrk","vendor/layout/api/core/ratio.lsrk",
         "vendor/layout/api/core/host.lsrk","vendor/layout/api/lengths/core_power.lsrk",
         "vendor/layout/api/lengths/percentage.lsrk","vendor/layout/api/lengths/calculation.lsrk",
         "vendor/layout/api/lengths/resolve.lsrk","vendor/layout/api/views/scroll.lsrk","shared.lsrk",
         "geometry/logical.lsrk","geometry/geometry.lsrk","geometry/resolution.lsrk",
         "geometry/metrics.lsrk","geometry/style_input.lsrk","geometry/oracle/sizing.lsrk"]
fixture=Path("geometry/oracle/sizing.bin.xz")


def tests(rows):
    batches=[]
    buf=bytearray()
    for row in rows:
        if len(buf)+len(row)>24000 and buf:
            batches.append(buf)
            buf=bytearray()
        buf.extend(row)
    if buf:
        batches.append(buf)
    lines=[]
    for i,b in enumerate(batches):
        literal="".join(f"\\x{x:02x}" for x in b)
        lines.append(f'pub fn test_lb_sizing_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn lb_metric_check(b"{literal}")\n')
    return "".join(lines),len(lines)


def run_rows(data):
    p=0
    while p<len(data):
        n=struct.unpack_from("<I",data,p)[0]+88
        assert n>=516 and p+n<=len(data)
        yield data[p:p+n]
        p+=n


def check_sizes(regenerate=True):
    if regenerate: collect()
    data=(tmp/"metrics.bin").read_bytes()
    assert data==lzma.decompress(fixture.read_bytes())
    rows=list(run_rows(data))
    source=join(sources)
    code,n=tests(rows)
    report={"distinct":len(rows),"sha256":hashlib.sha256(data).hexdigest(),
            "diagnostics":dict(Counter(row[-84] for row in rows))}
    report["tests"]=execute("dimensions",source+code,n)
    path=geo/"measure.lsrk"
    path.write_text(source)
    for target in ("native64","wasm32"):
        info=json.loads(run(laser,"verify",path,"--target="+target,"--lean","--json"))
        assert info["ok"] and info["lean_certify_ok"]
        report[target]={"approved":info["lean_approved_sites"],"total":info["lean_total_sites"]}
    for arm,flags in (("release",[]),("forced",["--force-all-checks"])):
        wasm=geo/("sizes_"+arm+".wasm")
        info=json.loads(run(laser,"build",path,"--target=wasm32","--release","--lean",*flags,"-o",wasm,"--json"))
        assert info["ok"]
        run("node","geometry/oracle/metrics.mjs",wasm,tmp/"metrics.bin")
        report[arm]={key:info[key] for key in ["lean_approved","lean_total","wasm_bytes","checks_emitted"]}
    return report


if __name__=="__main__":
    print(check_sizes(False))
