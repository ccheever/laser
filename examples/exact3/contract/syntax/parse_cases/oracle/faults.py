"""Seed individual faults in disposable joins, never in a sibling source."""
import json
import os
from pathlib import Path
import re
import struct
import subprocess

oracle = Path(__file__).resolve().parent


def check(commands):
    code = Path("cases.lsrk").read_text()
    # Each mutant uses the same replay as the positive side, restricted
    # to the family it should affect. An entry rejection is not a kill.
    streams = Path("streams.lsrk").read_text().split("const CS_CASES_1:")[0]
    faults = [
        ("origin",streams,"var col=origin.col","var col=1","inputs"),
        ("served",code,"tag==1 and served","tag==1 and not served","form"),
        ("direction",code,"desc=as_u32(directions[i])","desc=0","collection"),
        ("endpoint",code,"range[1]=end-1","range[1]=start","extent"),
        ("sign",code,"bits[1]=bits[1]^2147483648","bits[1]=bits[1]^0","extent"),
    ]
    result = {}
    for name,source,old,new,family in faults:
        assert source.count(old)==1,(name,old)
        changed = source.replace(old,new)
        changed = re.sub(r"^pub fn test_cs_cases_(?!"+family+r"_).*\n  return .*\n","",changed,flags=re.M)
        path = "fault_"+name+".lsrk"
        Path(path).write_text(changed)
        args = ["test",path,"--pilot-fuel","1000000000","--json"]
        commands.append("$LASER "+" ".join(args))
        print("Seeding",name,flush=True)
        proc = subprocess.run([os.environ["LASER"],*args],stdout=subprocess.PIPE,check=False)
        Path(path+".json").write_bytes(proc.stdout)
        report = json.loads(proc.stdout)
        assert proc.returncode == 1 and not report["ok"] and report["failed"]>0, name
        assert report["entries"][0]["status"]=="complete" and not report["fuel_exhausted"]
        failed = [f["test"] for f in report["failures"]]
        assert all(t.startswith("test_cs_cases_"+family+"_") for t in failed)
        result[name]=failed
    return result


def first_difference():
    queries = Path("queries.bin").read_bytes()
    with open("stock.bin","rb") as a,open("adapted.bin","rb") as b:
        i = 0
        while i < len(queries):
            op,n,sid = struct.unpack_from("<3I",queries,i)
            src = queries[i+12:i+12+n]
            i += 12+n
            left,right = [f.read(int.from_bytes(f.read(4),"little")) for f in (a,b)]
            if left!=right:
                j = next((k for k,(x,y) in enumerate(zip(left,right)) if x!=y),min(len(left),len(right)))
                raise AssertionError((op,sid,src,j,left[j:j+200],right[j:j+200]))
    raise AssertionError("mismatched answer framing")
