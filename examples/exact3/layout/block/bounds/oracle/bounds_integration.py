from run import *
from traces import capable
import runpy

def audit(link):
    if not capable():return {"skipped":"arm64 macOS fixture"}
    work=workspace("parity")
    runpy.run_path("bounds/oracle/overlay.py")["install"](work,False,True)
    counts,data=suite("parity","block",link,["--test","bounded_runs"])
    assert counts["passed"]==12
    parts=re.split(rb"(?m)^test ([\w:]+) \.\.\. ",data)
    hits={k.decode():log.count(b"lb-cost checked") for k,log in zip(parts[1::2],parts[2::2]) if b"lb-cost checked" in log}
    assert len(hits)==8 and hits["cost_edges"]==4096
    return hits

def bypass(label,link):
    work=workspace(label)
    root=work/"layout/block"
    tests=[
        ("metrics","src/geometry.rs","lb_new_metrics","return Err(UnitDiagnostic::Saturated);",
         "a_paragraph_posts_all_its_missing_runs_together"),
        ("frame","src/lib.rs","frame_call","return [0;16];","lines_of_several_chunks_are_published_as_one_list"),
        ("cost","tests/bounded_runs.rs","publish","*","a_run_is_judged_on_every_reading"),
    ]
    if link:runpy.run_path("bounds/oracle/overlay.py")["install"](work,False,True)
    results={}
    for tag,file,entry,change,case in tests:
        p=root/file
        src=p.read_text()
        results[tag]={}
        for skip in ("false","true"):
            bad=bool(link) and skip=="true"
            if bad:
                if change=="*":
                    call="assert!(lb_native::lb_cost_call(&data,&mut d).unwrap());"
                    assert src.count(call)==1
                    p.write_text(src.replace(call,""))
                else:
                    i=src.index("{",src.index("fn "+entry+"("))+1
                    p.write_text(src[:i]+change+src[i:])
            stats,output=suite(label,"block",link,["--test","bounded_runs",case],expect_failure=bad)
            if bad:
                assert b"panicked at" in output
                p.write_text(src)
            assert stats["passed"]+stats["failed"]==1
            results[tag][skip]=stats["passed"]
    return results
