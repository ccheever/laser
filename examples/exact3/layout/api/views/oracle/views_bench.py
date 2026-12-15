from common import *

def bench():
    binding=OUT/"libbench_k.rlib"
    run("rustc","--edition=2021","--crate-type=rlib","--crate-name=views_k","-Copt-level=3",
        OUT/"views.rs",f"-Lnative={OUT}","-lstatic=views","-o",binding,cwd=RUST)
    run("rustc",*lead.rust(),"--extern",f"views_k={binding}",HERE/"oracle/bench.rs","-o",OUT/"bench",cwd=RUST)
    print("Physical scrollport, 262144 queries per sample, two warmup pairs",flush=True)
    run("uptime")
    run(OUT/"bench")
    for mode in ["rust","k"]:
        run("/usr/bin/time","-f",mode+" max RSS %M KiB",OUT/"bench",mode)
