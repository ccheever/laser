import os, subprocess, sys
from pathlib import Path

def bench(run, compile_driver, game, target):
    flags=["-O","-Ccodegen-units=1","-Coverflow-checks=yes"]
    compile_driver("bench",True,flags,game,target)
    Path("bench").rename("rust")
    os.environ["TREE_ABI"]=str(Path.cwd()/"abi/tree.rs")
    os.environ["RUSTFLAGS"]="-Lnative="+str(Path.cwd())
    os.environ["CARGO_TARGET_DIR"]=str(Path.cwd()/"bench-target")
    compile_driver("bench",True,flags+["-Lnative="+str(Path.cwd())],
                   Path.cwd()/"integrated/game",Path(os.environ["CARGO_TARGET_DIR"]))
    Path("bench").rename("k")
    print("Forest(1000) mixed child cursors, 200000 loops")
    print("pair,rust_ns,k_ns,rust_peak_kib,k_peak_kib,checksum")
    for pair in range(8):
        result={}
        for name in (["k","rust"] if pair%2 else ["rust","k"]):
            with subprocess.Popen(["./"+name],stdout=subprocess.PIPE,text=True) as child:
                line=child.stdout.read()
                _,status,usage=os.wait4(child.pid,0)
                child.returncode=os.waitstatus_to_exitcode(status)
                assert child.returncode==0
            peak=usage.ru_maxrss//1024 if sys.platform=="darwin" else usage.ru_maxrss
            result[name]=line.strip().split()+[str(peak)]
        r,k=result["rust"],result["k"]
        assert r[1]==k[1]
        if pair: print(",".join([str(pair),r[0],k[0],r[2],k[2],k[1]]),flush=True)
