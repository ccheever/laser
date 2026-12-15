import json, os, platform, struct, subprocess, sys
from pathlib import Path
HERE=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(HERE.parent/"oracle"))
from run import LASER, RUST, API, SOURCES, rust, run, verify, build
OUT=Path(os.environ["TMPDIR"]).resolve() if Path(os.environ["TMPDIR"]).name=="leaf" else Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"leaf"
os.environ["TMPDIR"]=str(OUT)
os.chdir(HERE)
def join():
    paths=[API/p for p in SOURCES]
    for g in ["lengths","tree","graph","leaf"]:
        base=API/g
        paths.extend(base/p for p in (base/"SOURCES").read_text().splitlines() if p)
    return "\n".join(p.read_text() for p in paths+[Path("oracle/transport.lsrk"),Path("oracle/wire.lsrk")])

def vectors():
    run("rustc",*rust(),HERE/"oracle/vectors.rs","-o",OUT/"vectors",cwd=RUST)
    return [tuple(map(json.loads,line.split("\t"))) for line in run(OUT/"vectors",capture=True).splitlines()]

def replay(src,rows):
    test=OUT/"leaf_tests.lsrk"
    code=src+"\n"+Path("oracle/replay.lsrk").read_text()
    for i in range(0,len(rows),30):
        b=bytearray()
        for w,d in rows[i:i+30]:
            b.extend(struct.pack(f"<BB{len(w)+len(d)}Q",len(w),len(d),*w,*d))
        literal="".join(f"\\x{x:02x}" for x in b)
        code+=f'\npub fn test_la_leaf_{i}() -> bool:\n\treturn la_leaf_replay(b"{literal}")\n'
    test.write_text(code)
    return run(LASER,"test",test,"--target=native64",capture=True)

def main():
    src=join()
    path=OUT/"leaf.lsrk"
    path.write_text(src)
    counts={}
    for target in ["native64","wasm32"]:
        counts[target]=verify(path,target)
        args=["--emit-abi",OUT,"--static-lib",OUT/"libleaf.a"] if target=="native64" else ["-o",OUT/"leaf.wasm"]
        build(path,target,args)
    rows=vectors()
    report=replay(src,rows)
    print(report)
    evidence=dict(host=platform.platform(),rust="fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f",
        compiler="dc92ac9bdf9c69cb80b57c2959c232341494323a",
        rung1=dict(commands=["laser verify leaf.lsrk --lean --json","laser build leaf.lsrk --release --lean"],targets=counts),
        differential=dict(command="laser test leaf_tests.lsrk --target=native64",vectors=len(rows),log=report))
    Path("evidence.json").write_text(json.dumps(evidence,indent=2)+"\n")
if __name__=="__main__": main()
