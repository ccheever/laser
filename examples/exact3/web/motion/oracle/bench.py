import json,statistics,subprocess,os
from pathlib import Path
def benchmark(run,work,env,libs):
    run('rustc','--edition=2021','-Cpanic=abort','-O','oracle/bench.rs',*libs,'-L',work,'-lstatic=wm','-o',work/'bench',env=dict(env,BINDINGS=str(work/'webmotion.rs')))
    lines=run(work/'bench').splitlines()
    rust,k=map(int,lines[0].split())
    samples=[list(map(int,l.split())) for l in lines[1:]]
    cost=[k/r-1 for r,k,c in samples]
    data=dict(workload='new + six pan samples + release + drop',iterations=20000,
              rust_motion_bytes=rust,k_state_request_reply_bytes=k,
              ns_columns=['Rust','K','Rust control'],raw_ns=samples,
              paired_median=statistics.median(cost),quartiles=statistics.quantiles(cost,n=4),
              control_median=statistics.median(c/r-1 for r,k,c in samples))
    print(json.dumps(data,indent=2))
    (work/'baseline.json').write_text(json.dumps(data,indent=2)+'\n')
