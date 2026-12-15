import re
import runpy
import struct
from collections import Counter
from pathlib import Path
from run import run, suite, tmp, workspace

here=Path("flow/oracle")
install=runpy.run_path(str(here/"overlay.py"))["install"]

def harvest():
    directory=tmp/"collector"
    directory.mkdir(exist_ok=True)
    run("rustc","--edition=2021","-O","--crate-type","rlib","--crate-name","lb_native",
        here/"collect.rs","--out-dir",directory)
    install(workspace("reference"),True,True)
    counts,data=suite("reference","block",directory)
    return counts,data

def unpack(data):
    rows=set()
    by_test={}
    for case in re.split(rb"(?m)^test ([^ \r\n]+) \.\.\. ",data)[1:]:
        if b"LBFx" not in case:
            if b"\n" not in case: name=case.decode()
            continue
        for m in re.finditer(b"LBFx",case):
            i=m.end()
            n=int.from_bytes(case[i:i+4],"little")
            row=case[i+4:i+4+4*n]
            assert case[i+4+4*n:i+8+4*n]==b"LB!!"
            rows.add(row)
            by_test[name]=by_test.get(name,0)+1
    assert sum(by_test.values())==data.count(b"LBFx")
    return sorted(rows),by_test

if __name__=="__main__":
    stats,data=harvest()
    rows,cases=unpack(data)
    print(stats,len(rows),len(cases))
