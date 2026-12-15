"""Replay the affected module's committed Rust vectors inside kmutate's copy."""
from pathlib import Path
import csv
import json
import sys
import diagnostic_check
import frame_check
import literal_check
import replay
import run
import shadow_check
import string_check

def trace(name):
    with Path("oracle",name+".tsv").open() as f:
        return list(csv.reader(f,delimiter="\t"))

def main(module):
    suite={
        "url":("url",["url"],None,()),
        "frame":("frame",["frame","frames"],frame_check,()),
        "frames":("frame",["frame","frames"],frame_check,()),
        "sink":("diagnostics",diagnostic_check.MODULES,diagnostic_check,()),
        "surface_arguments":("diagnostics",diagnostic_check.MODULES,diagnostic_check,()),
        "literals":("literals",literal_check.MODULES,literal_check,("fields","number")),
        "shadows":("shadows",shadow_check.MODULES,shadow_check,("fields","number")),
        "strings":("strings",string_check.MODULES,string_check,()),
    }
    name,modules,driver,extra=suite[module]
    rows=trace(name)
    tests=driver.render(rows,run.lit) if driver else run.render(rows)
    s=Path("shared.lsrk").read_text()+"\n"
    s+=replay.test_code({m:Path("vendor/base",m+".lsrk").read_text() for m in ["text",*extra]},"")
    s+=replay.test_code(replay.codes(modules),tests)
    p=run.work/"mutated.lsrk"
    p.write_text(s)
    result=json.loads(run.run(run.laser,"test",p,"--json"))
    assert result["ok"] and result["passed"]==tests.count("pub fn test_ct_")
    assert set(result["arms"])=={"native-o3","native-asan-ubsan","pilot"}

if __name__=="__main__":
    main(sys.argv[1])
