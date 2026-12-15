"""Count disabled test spans from the pinned sources, including attributes."""
import csv
from pathlib import Path as P

def excluded(tree):
    guard='#[cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]'
    rows={}
    with open("coverage.csv") as f:
        entries=list(csv.DictReader(f))
    assert len(entries)==len(set(x["rust_path"] for x in entries))
    for entry in entries:
        path=entry["rust_path"]
        raw=(tree/path).read_bytes()
        assert raw.count(b"\n")==int(entry["rust_lines"]),path
        lines=raw.decode().splitlines()
        spans=[]
        for i,line in enumerate(lines):
            if line not in (guard, '#[cfg(target_os = "linux")]'): continue
            if lines[i+1].startswith("mod "):
                stop=lines.index("}",i+1)
                for at in range(i+1,stop):
                    if lines[at].strip()=="#[test]":
                        name=lines[at+1].strip().split("(")[0][3:]
                        spans.append([name,at+1,lines.index("    }",at+1)+1])
                continue
            j=i+1
            while lines[j].startswith("#["): j+=1
            if "#[test]" not in lines[max(0,i-1):j]: continue
            if not lines[j].startswith("fn "): continue
            start=i-int(i>0 and lines[i-1]=="#[test]")
            end=lines.index("}",j)+1
            spans.append([lines[j].split("(")[0][3:],start+1,end])
        if spans:
            rows[path]=dict(cases=spans,lines=sum(b-a+1 for _,a,b in spans),total=len(lines))
    return rows
