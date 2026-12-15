"""Reproduce the independent per-file kmutate sample and reject new survivors."""
from pathlib import Path
import os, subprocess, sys, tempfile
from focused import suites

def summarize(folder):
    files=sorted(set(suites)|{"transport","messages","scope","hub","request","parser_messages"})
    assert set(files)=={p.stem for p in Path(".").glob("*.lsrk") if p.stem!="types"}
    result=[]
    for name in files:
        header,row=(folder/(name+".tsv")).read_text().splitlines()
        fields=row.split("\t",7)
        assert fields[0]==name+".lsrk",row
        assert fields[-1].strip()==Path(fields[0]).read_text().splitlines()[int(fields[1])-1].strip(),row
        if fields[5]!="refused":
            assert fields[:6]==["hints.lsrk","66","1","<","<=","SURVIVED"],row
        result.append(row)
    Path("oracle/kmutate.tsv").write_text("\n".join([header]+result)+"\n")
    print("Seeded",len(files),"survived",sum("\tSURVIVED\t" in r for r in result))

def sample(folder,names):
    for name in names:
        cmd='if test -n "${LANE_ROOT:-}" && test -f "$LANE_ROOT/lane-env.sh"; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/focused.py '+name
        out=folder/(name+".tsv")
        r=subprocess.run(["kmutate",name+".lsrk","--root",".","--max","1","--seed","1","--jobs","1","--out",out,"--run",cmd])
        assert r.returncode==0 or (name=="hints" and r.returncode==1 and out.exists()),name

if __name__=="__main__":
    with tempfile.TemporaryDirectory() as d:
        folder=Path(d)
        sample(folder,sorted(set(suites)|{"transport","messages","scope","hub","request","parser_messages"}))
        summarize(folder)
