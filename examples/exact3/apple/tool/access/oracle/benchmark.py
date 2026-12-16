import json, os, shutil
from pathlib import Path

def bench(work,run):
    source=(Path(os.environ["RUST_TREE"])/"apple/tool/tests/accessibility.rs").read_text()
    start=source.index("format!(",source.index("fn socket_path("))
    body=source[start:source.index("))\n}",start)+1].replace("std::process::id()","pid")
    (work/"reference.rs").write_text("fn reference(fixture:&str,pid:u32)->String{"+body+"}")
    values=[json.loads(x) for x in Path("oracle/socket.jsonl").read_text().splitlines()]
    items=",".join(f'({json.dumps(s,ensure_ascii=False)},{p})' for s,p,_ in values)
    (work/"inputs.rs").write_text("const INPUTS:&[(&str,u32)]=&["+items+"];")
    shutil.copyfile("oracle/bench.rs",work/"bench.rs")
    run("bench_build",["rustc","-O","--edition=2021","bench.rs","-L","native=.","-l","static=access","-o","bench"])
    log,row=run("bench",["./bench"])
    pairs=[list(map(int,x.split())) for x in log.splitlines()]
    assert len(pairs)==9 and all(len(x)==7 for x in pairs)
    row.update(workload="resident socket name",calls=len(values)*2000,
               columns="rust_ns k_ns rust_bytes k_bytes rust_allocs k_allocs repeat_rust_ns".split(),samples=pairs)
    print(json.dumps(row))
