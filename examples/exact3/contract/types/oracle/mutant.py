"""Replay the affected module's committed Rust vectors inside kmutate's copy."""
from pathlib import Path
import csv
import json
import os
import subprocess
import sys
import diagnostic_check
import frame_check
import literal_check
import replay
import run
import shadow_check
import string_check
import ph_check
import rec_check

def trace(name):
    with Path("oracle",name+".tsv").open() as f:
        return list(csv.reader(f,delimiter="\t"))

def main(module):
    suite={
        "records":("records",rec_check.MODULES,rec_check,("frame",)),
        "placeholder":("placeholder",ph_check.MODULES,ph_check,("fields","number")),
        "url":("url",["url"],None,()),
        "frame":("frame",["frame","frames"],frame_check,()),
        "frames":("frame",["frame","frames"],frame_check,()),
        "sink":("diagnostics",diagnostic_check.MODULES,diagnostic_check,()),
        "surface_arguments":("diagnostics",diagnostic_check.MODULES,diagnostic_check,()),
        "literals":("literals",literal_check.MODULES,literal_check,("fields","number")),
        "shadows":("shadows",shadow_check.MODULES,shadow_check,("fields","number")),
        "strings":("strings",string_check.MODULES,string_check,()),
    }
    if Path("shared",module+".lsrk").exists():
        import short_loan
        if module in short_loan.PROBES:
            short_loan.check(run,module)
        name="types" if module=="type_rows" else module
        p=run.stage_test(Path("shared","test_"+name+".lsrk"))
        result=json.loads(run.run(run.laser,"test",p,"--json"))
        assert result["ok"] and result["passed"]==p.read_text().count("pub fn test_ct_")
        return
    name,modules,driver,extra=suite[module]
    rows=trace(name)
    tests=driver.render(rows,run.lit) if driver else run.render(rows)
    s=Path("shared.lsrk").read_text()+"\n"
    if name in ("diagnostics","frame","records"):
        s+=Path("shared/type_rows.lsrk").read_text()+"\n"
    if name=="diagnostics":
        for provider in ("refusals","hole_store"):
            s+=Path("shared",provider+".lsrk").read_text()+"\n"
    s+=replay.test_code({m:Path("lead" if m=="frame" else "vendor/base",m+".lsrk").read_text() for m in ["text",*extra]},"")
    s+=replay.test_code(replay.codes(modules),tests)
    p=run.work/"mutated.lsrk"
    p.write_text(s)
    if os.environ.get("CT_MUTATE_WASM"):
        run.run(run.laser,"build",p,"--lean","--target=wasm32","--release","-o","mutated.wasm")
        try:
            count=subprocess.check_output(["node",run.root/"oracle/wasm.js",run.work/"mutated.wasm"],
                                          text=True,timeout=8)
        except subprocess.TimeoutExpired:
            log=Path(os.environ["CT_MUTATE_WASM"])
            with log.open("a") as f:
                print(module,Path.cwd().name,run.work.name,file=f)
            raise
        assert int(count)==tests.count("pub fn test_ct_")
        return
    result=json.loads(run.run(run.laser,"test",p,"--json"))
    assert result["ok"] and result["passed"]==tests.count("pub fn test_ct_")
    assert set(result["arms"])=={"native-o3","native-asan-ubsan","pilot"}

if __name__=="__main__":
    main(sys.argv[1])
