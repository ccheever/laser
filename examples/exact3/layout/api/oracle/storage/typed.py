"""Checked-in Rust results for typed root pages and inline patch counts."""
import hashlib
import json
import lzma
from pathlib import Path
import subprocess
import tempfile

from run import API, OUT, RUST, build, join, run, rust


def fixture(folder):
    path=folder/"typed.bin"
    path.write_bytes(lzma.decompress(Path("oracle/storage/typed.xz").read_bytes()))
    return path


def replay(module):
    wire=fixture(module.parent)
    counts=json.loads(run("node","oracle/accepted.mjs",module,wire,capture=True))
    assert counts["stock_rows"]*40==wire.stat().st_size
    return {**counts,"sha256":hashlib.sha256(wire.read_bytes()).hexdigest()}


SEEDS=[
    ("owner first hold","counts[as_u32(status)]=1","counts[as_u32(status)]=2"),
    ("owner increment","counts[id]=current+1","counts[id]=current+2"),
    ("owner limit","if current>=limit: return 4","if current>limit: return 4"),
    ("owner release","counts[id]=0","counts[id]=current"),
    ("owner iteration","row[1]=counts[id]","row[1]=counts[id]+1"),
    ("root copy","row[0]=rows[as_u32(entry)]","row[0]=rows[0]"),
    ("root publication","if put: rows[slot]=row[0]","if put: rows[slot]=prior"),
    ("root displacement","if not put or la_pages_len(meta)==before:","if not put:"),
    ("short write loan","as_u32(meta[LA_PG_HANDLES]>>32)>rows.len","as_u32(meta[LA_PG_HANDLES]>>32)>rows.len+1"),
    ("count increment","next=count+1","next=count+2"),
    ("count decrement","else: next=count-1","else: next=count+1"),
    ("forget last count","if op==20 or count>1:","if op==20 or count>=1:"),
]


def check():
    run("rustc",*rust(),API/"oracle/storage/typed.rs","-o",OUT/"typed_stock",cwd=RUST)
    stock=subprocess.check_output([OUT/"typed_stock"])
    wire=OUT/"typed.bin"
    assert stock==wire.read_bytes()
    src=join()
    from run import SOURCES
    from sweeps import sweep
    evidence = {}
    files = [*SOURCES, "core/product.lsrk", "oracle/storage/typed.py",
             "oracle/storage/typed.rs", "oracle/storage/typed.xz",
             "oracle/accepted.mjs", "oracle/wasm-cc.sh", wire]
    with tempfile.TemporaryDirectory(dir=OUT) as tmp:
        path=Path(tmp)/"typed.lsrk"
        wasm=path.with_suffix(".wasm")

        def replay_source(text):
            path.write_text(text)
            build(path,"wasm32",["-o",wasm])
            return subprocess.run(["node","oracle/accepted.mjs",wasm,wire],
                                  capture_output=True,text=True,timeout=60)

        control = replay_source(src)
        assert not control.returncode and json.loads(control.stdout)["stock_rows"]*40==len(stock),control.stderr

        def reject_seeds():
            refused = {}
            for name,old,new in SEEDS:
                assert old and src.count(old)==1,(name,src.count(old))
                p = replay_source(src.replace(old,new))
                assert p.returncode>0 and "AssertionError" in p.stderr,(name,p.stderr)
                refused[name] = "AssertionError"
                print("typed storage rejected",name,flush=True)
            return refused

        result = sweep("typed", SEEDS, src, files, reject_seeds, evidence)
    return {"rows":len(stock)//40,"sha256":hashlib.sha256(stock).hexdigest(),
            "mutations":list(result),"sweeps":evidence}
