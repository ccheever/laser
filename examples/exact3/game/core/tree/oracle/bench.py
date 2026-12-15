import os, re, subprocess, sys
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
    measure()

def measure():
    print("Forest(1000) mixed child cursors, 200000 loops")
    print("pair,rust_ns,k_ns,rust_peak_kib,k_peak_kib,checksum")
    for pair in range(8):
        result={}
        for name in (["k","rust"] if pair%2 else ["rust","k"]):
            # A small launcher avoids inheriting Python's high water
            # memory use between fork and exec. Both platforms run the
            # same benchmark executable and report process peak in KiB.
            darwin=sys.platform=="darwin"
            options=["-l"] if darwin else ["-f","%M"]
            sample=subprocess.run(["time",*options,"./"+name],text=True,
                                  capture_output=True,check=True)
            peak=(int(re.search(r"(\d+)\s+maximum resident set size",sample.stderr)[1])//1024
                  if darwin else int(sample.stderr.strip().splitlines()[-1]))
            result[name]=sample.stdout.strip().split()+[str(peak)]
        r,k=result["rust"],result["k"]
        assert r[1]==k[1]
        if pair: print(",".join([str(pair),r[0],k[0],r[2],k[2],k[1]]),flush=True)
