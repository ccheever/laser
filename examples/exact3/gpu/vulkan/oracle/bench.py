import json, os, platform, shutil, subprocess
from pathlib import Path

def benchmark(s, run):
    tree=s/"benchmark"
    if tree.exists(): shutil.rmtree(tree)
    shutil.copytree(Path(os.environ["RUST_TREE"])/"gpu",tree,ignore=shutil.ignore_patterns(".git","target"))
    shutil.copyfile("oracle/bench.rs",tree/"vulkan/examples/gv_bench.rs")
    result=run(["cargo","rustc","--manifest-path",tree/"Cargo.toml","--offline","--locked","--release",
                "-p","exact-gpu-vulkan","--example","gv_bench","--message-format=json","--",
                "-L",f"native={s}","-l","static=gv"],"bench-build.log",env={**os.environ,"GV_ABI":str(s/"abi/gv.rs")})
    records=[json.loads(l) for l in result.splitlines() if l.startswith("{")]
    exe=next(r["executable"] for r in records if r.get("executable") and r["target"]["name"]=="gv_bench")
    print("pair,language,calls,checksum,ns,peak_rss_bytes")
    baseline=None
    for pair in range(8):
        for lang in (["Rust","K"] if pair%2==0 else ["K","Rust"]):
            with (s/"sample").open("w+") as out:
                p=subprocess.Popen([exe,lang],stdout=out)
                _,status,usage=os.wait4(p.pid,0)
                p.returncode=os.waitstatus_to_exitcode(status)
                assert not p.returncode
                out.seek(0)
                calls,checksum,ns=map(int,out.read().split())
            if baseline is None: baseline=calls,checksum
            assert baseline==(calls,checksum)
            rss=usage.ru_maxrss*(1 if platform.system()=="Darwin" else 1024)
            if pair: print(pair,lang,calls,checksum,ns,rss,sep=",")
