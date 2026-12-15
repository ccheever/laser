"""Fresh differential byte streams, independent of fixed scalar vectors."""
import hashlib
import os
from run import API, OUT, RUST, run, rust


def native():
    os.environ["LA_BINDING"]=str(OUT/"layout.rs")
    stream=OUT/"hashes.bin"
    run("rustc",*rust(),f"-Lnative={OUT}","-lstatic=layout",
        API/"oracle/hash.rs","-o",OUT/"hash",cwd=RUST)
    a,b,c,seed=run(OUT/"hash",stream,capture=True).split()
    count,total,writes=map(int,(a,b,c))
    assert count>=1_000_000 and total>0 and writes==4*count
    assert stream.stat().st_size==32*count+total
    with stream.open("rb") as f:
        digest=hashlib.file_digest(f,"sha256").hexdigest()
    result=dict(cases=count,bytes=total,writes=writes,seed=seed,sha256=digest)
    print("native streaming hashes",result,flush=True)
    return result


def wasm(report):
    result=run("node","oracle/hash.mjs",OUT/"layout.wasm",OUT/"hashes.bin",capture=True)
    assert list(map(int,result.split()))==[report[k] for k in ("cases","bytes","writes")]
    print("wasm32 streaming hashes",result.strip(),flush=True)
