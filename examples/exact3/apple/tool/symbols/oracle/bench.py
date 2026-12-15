import json, os, shutil
from pathlib import Path

def bench(run,work,tree,flags):
    src = tree/"apple/tool/src"
    (work/"ledger").mkdir(exist_ok=True)
    for path in ["ledger.rs","ledger/v0.rs"]:
        shutil.copyfile(src/path,work/path)
    for path in ["bench.rs","names.tsv"]:
        shutil.copyfile(Path("oracle")/path,work/path)
    run(["rustc","--edition=2021","-O","bench.rs",*flags,"-Lnative=.","-lstatic=symbols"])
    pairs=[]
    for i in range(7):
        pair={}
        for label in (["rust","k"] if i%2==0 else ["k","rust"]):
            pid=os.fork()
            if not pid:
                fd=os.open(work/"timing.txt",os.O_CREAT|os.O_WRONLY|os.O_TRUNC,0o600)
                os.dup2(fd,1)
                os.execl(str(work/"bench"),"bench",label)
            _,status,usage=os.wait4(pid,0)
            assert status==0
            ns,calls=map(int,(work/"timing.txt").read_text().split())
            pair[label]=dict(ns=ns,calls=calls,peak_rss_bytes=usage.ru_maxrss*(1 if os.uname().sysname=="Darwin" else 1024))
        pairs.append(pair)
        print(pair,flush=True)
    Path("bench.json").write_text(json.dumps(dict(workload="rust_crate",pairs=pairs),indent=2)+"\n")
