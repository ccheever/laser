import json, statistics
from check import src,work,run,pack,laser
from fixtures import read_vectors
from build import library

def benchmark():
    vectors=read_vectors(src/"oracle/order.jsonl")
    rows=max((v['rows'] for v in vectors if 'rows' in v),key=len)
    assert len(rows)==22
    (work/"batch.bin").write_bytes(pack(rows))
    (work/"bench.rs").write_bytes((src/"oracle/bench.rs").read_bytes())
    (work/"reference.rs").write_bytes((src/"oracle/reference.rs").read_bytes())
    library("order",(src/"order.lsrk").read_text(),"pf_order_")
    run("rustc","--edition=2024","-O","bench.rs","-L","native=.","-l","static=order","-o","bench")
    values=run("./bench")
    print("Admission ordering, 22 diagnostics. Rust, K and Rust repeat in ns per 4000 calls")
    lines=values.splitlines()
    data,scratch=map(int,lines.pop(0).split())
    samples=[list(map(int,s.split())) for s in lines]
    ratios=sorted(k/r for r,k,_ in samples)
    record=dict(workload="admission_order_22",laser=run(laser,"--version").strip(),
                rustc=run("rustc","--version").strip(),input_bytes=data,scratch_bytes_each=scratch,
                calls=4000,columns=["rust_ns","k_ns","rust_repeat_ns"],samples=samples,
                median_ratio=statistics.median(ratios),paired_range=[ratios[0],ratios[-1]],
                median_noise=statistics.median(abs(t/r-1) for r,_,t in samples))
    for line in lines: print(line)
    print("Median K/Rust",record["median_ratio"])
    (work/"baseline.json").write_text(json.dumps(record,indent=2)+"\n")
