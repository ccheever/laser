"""Supply source bytes, inventory and Cargo output. Compare the K report byte for byte."""
import ctypes as c
from pathlib import Path
import os
import re
import difflib

u=Path(os.environ["OUT_DIR"])
src=Path(os.environ["RUST_TREE"])
unit=src/"layout/unit"
solvers=["unit","api","block","flex","grid","columns","shapes"]
table=(unit/"floats.toml").read_bytes()
lib=c.CDLL(str(u/"audit.dylib"))
U=c.c_uint32
class Slice(c.Structure):
    _fields_=[("ptr",c.c_char_p),("len",U)]
class Result(c.Structure):
    _fields_=[(k,U) for k in ["status","length","sites","refusals"]]

def feed(mode,data,capacity=500000):
    result=Result()
    dst=c.create_string_buffer(b"!"*capacity)
    assert len(data)<2**32
    status=lib.laser_lu_audit(Slice(data,len(data)),mode,Slice(c.cast(dst,c.c_char_p),capacity),c.byref(result))
    assert status==0,("trap",status)
    assert dst.raw[result.length:capacity]==b"!"*(capacity-result.length)
    return result,dst.raw[:result.length].decode()

def run(mode, name):
    parts=[b"" if mode==3 else table]
    for solver in solvers[:1] if mode==0 else solvers:
        path="layout/"+solver
        parts.extend([b"*",path.encode()])
        if mode==3: continue
        where=src/path/("examples" if mode==2 else "src")
        for file in sorted(where.rglob("*.rs")):
            parts.extend([str(file.relative_to(src)).encode(),file.read_bytes()])
        parts.extend([b"",b""])
        if mode in (1,2):
            pkg="exact-layout"+("-"+solver if solver!="api" else "")
            dump="seeded_float_sum" if mode==2 else pkg
            parts.extend([b"@",(u/(dump+".dump")).read_bytes()])
        if mode==2: break
    if mode in (1,3):
        for group in ("layout","text"):
            for file in sorted((src/group).glob("*/Cargo.toml")):
                parts.extend([b"+",str(file.parent.relative_to(src)).encode()])
    parts.append(b"")
    payload=b"\0".join(parts)
    result,report=feed(mode,payload)
    print(name,result.status,result.sites,result.refusals,flush=True)
    assert result.status==0
    (u/(name+".log")).write_text(report)
    if mode==0:
        assert not result.refusals,report
        assert feed(mode,payload,1)[0].status==4
        duplicate=table+b'\n["layout/unit/src/lib.rs"]\nclass = "conversion"\nreason = "r"\n'
        rejected,body=feed(mode,b"\0".join([duplicate]+parts[1:]))
        assert (rejected.status,rejected.length,rejected.sites,rejected.refusals,body)==(2,0,0,0,"")
        print("Duplicate file refused without publication")
        i=parts.index(b"layout/unit/src/lib.rs")+1
        source=parts[i]
        probes=(u/"utf8.txt").read_text().splitlines()
        assert len(probes)==30
        for probe in probes:
            text,valid=probe.split()
            if text=="00": continue  # NUL is the bundle delimiter.
            parts[i]=source+b"\n// "+bytes.fromhex(text)
            r,body=feed(mode,b"\0".join(parts))
            if valid=="1":
                assert r.status==0 and body==report,probe
            else:
                assert r.status==1 and not body,probe
        print("UTF-8 bundle probes",len(probes)-1)
    if mode==3: assert "text/engine:" in report
    if mode==2:
        for item,counts in [
            ("Stored","stored 1"),("gaps","named 2, local 1, arithmetic 1, cast 2, call 1"),
            ("inferred","local 2, comparison 1, call 4, constant 1, field 1"),
            ("main","local 1, arithmetic 1, cast 1, constant 2, field 2")]:
            assert f'layout/unit/examples/seeded_float_sum.rs: "{item}" = "{counts}" is read and the file is not listed' in report,report
    if mode==1:
        rust=(u/"hourly.log").read_text()
        expected=re.findall(r'(?:SITE |CLASS |^layout/|^text/).*',rust,re.M)
        diff=list(difflib.unified_diff(expected,report.splitlines(),n=1))
        if diff: print("\n".join(diff[:60]))
        assert not diff
        print("Identical site, class and refusal lines",len(expected))
        if result.refusals:
            print("\n".join(report.splitlines()[-result.refusals:]))
            print("floats_enter_only_where_the_table_says failed in both implementations")
        assert (u/"hourly.status").read_text().strip()!="0" and result.refusals==5
gate=(unit/"tests/unit_throughout.rs").read_bytes()
n=U()
assert lib.laser_lu_gate_count(Slice(gate,len(gate)),c.byref(n))==0 and n.value==0
assert feed(0,b"\xc0\x80")[0].status==1
for m,name in [(0,"package"),(3,"uncovered"),(2,"seed"),(1,"workspace-k")]:
    run(m,name)
