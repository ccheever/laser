import json
import os
from pathlib import Path
import platform
import subprocess
import sys
from workspace import prepare
from run import run, scratch, compiler_pin, rust_pin
from integrate import flags_for
import section

folder=Path(__file__).resolve().parent

def bench(source,plan):
    section.build(source)
    run("clang","-std=c11","-O3","-ffp-contract=off","-c","native/engine.c","-o","engine.o")
    run("ar","rcs","libengine.a","engine.o")
    run("rustc","--crate-type=rlib","--crate-name","engine_k","--edition=2021","-O",
        "-L","native=.","-l","static=engine","native/engine.rs","-o","libengine_k.rlib")
    for name in ("rust","k"):
        dest=prepare("timing_"+name)
        env=dict(os.environ)
        if name=="k":
            plan["stage"](dest/"text/engine/src")
            env.update(flags_for(True))
        path=dest/"text/engine/examples"
        path.mkdir(exist_ok=True)
        (path/"directions.rs").write_bytes((folder/"bench.rs").read_bytes())
        run("cargo","build","--release","--offline","--locked","--example","directions",
            "-p","exact-text",cwd=dest,env=env)
        import shutil
        shutil.copy(Path(env["CARGO_TARGET_DIR"])/"release/examples/directions",scratch/name)
    def sample(name):
        proc=subprocess.Popen([str(scratch/name)],cwd=scratch,stdout=subprocess.PIPE,text=True)
        _,status,usage=os.wait4(proc.pid,0)
        proc.returncode=os.waitstatus_to_exitcode(status)
        assert proc.returncode==0
        ns,checksum=map(int,proc.stdout.read().split())
        proc.stdout.close()
        return ns,usage.ru_maxrss*(1 if sys.platform=="darwin" else 1024),checksum
    rows=[]
    for i in range(10):
        order=["rust","k","rust"] if i%2==0 else ["k","rust","rust"]
        samples=[sample(n) for n in order]
        assert len(set(x[2] for x in samples))==1
        entry=dict(rust=samples[order.index("rust")],k=samples[order.index("k")],control=samples[2])
        if i: rows.append(entry)
        print(i,entry,flush=True)
    data=dict(workload="256 mixed paragraphs with alternating bases and visual ordering",
              columns=["elapsed_ns","peak_process_rss_bytes","checksum"],host=platform.platform(),
              compiler_pin=compiler_pin(),rust_pin=rust_pin,paired=rows)
    (folder.parent/"bench.json").write_text(json.dumps(data,indent=2)+"\n")
