"""Exercise the host with length resolution entirely inside K."""
import hashlib
from pathlib import Path

from laser_tests import laser_test
from run import API, OUT, RUST, run, rust

STRIDE = 149 * 4


def stock():
    wire=OUT/"roots.bin"
    run("rustc",*rust(),API/"oracle/roots.rs","-o",OUT/"roots",cwd=RUST)
    run(OUT/"roots",wire)
    data=wire.read_bytes()
    digest=hashlib.sha256(data).hexdigest()
    assert digest==Path("oracle/roots.sha256").read_text().strip(),digest
    assert len(data)==1320*STRIDE
    return data,digest


def batch(i,data):
    literal="".join(f"\\x{b:02x}" for b in data)
    return (f'fn test_la_roots_{i}() -> u32:\n\tfacets no_gc, fuel\n'
            f'\treturn la_roots_replay(data: b"{literal}")\n')


def check(data,digest):
    src=(OUT/"joined.lsrk").read_text()+"\n"+Path("oracle/roots.lsrk").read_text()
    path=OUT/"roots.lsrk"
    width=32*STRIDE
    tests=[batch(i,data[i:i+width]) for i in range(0,len(data),width)]
    path.write_text(src+"\n"+"\n".join(tests))
    report=laser_test(path)
    assert report["ok"] and not report["failed"] and report["passed"]==len(tests),report
    assert set(report["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    run("node","oracle/roots.mjs",OUT/"joined.wasm",OUT/"roots.bin")
    # A non-comparison table and an empty style give independent controls.
    mutants=[
        ("ignore comparison", "compare: src[0]!=0", "compare: false"),
        ("omit right padding", "padding=la_root_sides(src:, i: 11)", "padding=la_root_sides(src:, i: 51)"),
    ]
    from sweeps import sweep
    sample=batch(0,data[:STRIDE])+batch(1,data[792*STRIDE:824*STRIDE])

    def reject_seeds():
        killed={}
        mutant=OUT/"mutant-roots.lsrk"
        for name,old,new in mutants:
            assert src.count(old)==1
            mutant.write_text(src.replace(old,new)+"\n"+sample)
            detail=laser_test(mutant, expect_failure=True)
            assert detail["passed"]==detail["failed"]==1,(name,detail)
            assert detail["arms"]==report["arms"]
            killed[name]=detail["failed"]
        return killed

    evidence = {}
    files = ["oracle/roots.py", "oracle/roots.rs", "oracle/roots.lsrk",
             "oracle/roots.sha256", "oracle/roots.mjs", "oracle/adapter/integrate.py",
             "oracle/groups.py", OUT/"joined.lsrk", OUT/"roots.bin"]
    killed = sweep("roots", mutants, src+"\n"+sample, files, reject_seeds, evidence)
    result=dict(cases=len(data)//STRIDE,sha256=digest,batches=len(tests),
                arms=report["arms"],wasm32=True,mutations=killed,sweeps=evidence)
    print("joined host replay",result,flush=True)
    return result


if __name__=="__main__":
    check(*stock())
