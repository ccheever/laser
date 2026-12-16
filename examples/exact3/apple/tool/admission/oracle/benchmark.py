import os,shutil,json
from pathlib import Path
from check import run,work
from admission_cases import recorded
def benchmark():
    src=(Path(os.environ["RUST_TREE"])/"apple/tool/src/admit.rs").read_text()
    start=src.index("pub fn format_refusal_guidance(")
    (work/"reference.rs").write_text(src[start:src.index("\n}",start)+2])
    shutil.copyfile("oracle/bench.rs",work/"bench.rs")
    inputs=[r[0] for r in recorded("guidance")]
    (work/"inputs.rs").write_text("const INPUTS:&[&str]=&"+json.dumps(inputs,ensure_ascii=False).replace("\\u0000","\\0")+";")
    run("bench_build",["rustc","-O","--edition=2021","bench.rs","-L","native=.","-l","static=admission","-o","bench"])
    log,row=run("bench",["./bench"])
    pairs=[list(map(int,line.split())) for line in log.splitlines()]
    assert len(pairs)==9 and all(len(v)==6 for v in pairs)
    row.update(workload="guidance / publication",samples=pairs,lookups_per_arm=len(inputs)*2000,
               columns=["rust_ns","k_ns","rust_bytes","k_bytes","rust_allocs","k_allocs"])
    print(json.dumps(row),flush=True)
    return row
