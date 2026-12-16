import os, re, subprocess, sys
from pathlib import Path

def bench(compile_driver, game):
    flags=["-O","-Ccodegen-units=1","-Coverflow-checks=yes"]
    for name in ("bench","bench_codec"):
        compile_driver(name,True,flags,game)
        Path(name).rename(name+"_rust")
    # Links' Data alone, in one process: the original derive (as
    # generate.py copies it) against the adapter's codec.rs over K.
    hier=(game/"core/src/hier.rs").read_text()
    Path("original_links.rs").write_text(hier[hier.rindex("#[derive",0,hier.index("pub(crate) struct Links")):hier.index("/// An entity the hierarchy places")])
    Path("candidate_codec.rs").write_text((Path(__file__).parent/"adapter/codec.rs").read_text())
    compile_driver("bench_rows",True,flags+["-Lnative="+str(Path.cwd()),"-lstatic=tree"],game)
    os.environ["TREE_ABI"]=str(Path.cwd()/"abi/tree.rs")
    os.environ["RUSTFLAGS"]="-Lnative="+str(Path.cwd())
    os.environ["CARGO_TARGET_DIR"]=str(Path.cwd()/"bench-target")
    for name in ("bench","bench_codec"):
        compile_driver(name,True,flags+["-Lnative="+str(Path.cwd())],
                       Path.cwd()/"integrated/game")
        Path(name).rename(name+"_k")
    print(subprocess.run(["./bench_rows"],text=True,capture_output=True,check=True).stdout,flush=True)
    measure("bench","Forest(1000) mixed child cursors, 200000 loops")
    measure("bench_codec","Forest(1000) saved and loaded, 200 loops")

def measure(program,title):
    print(title)
    print("pair,rust_ns,k_ns,rust_peak_kib,k_peak_kib,checksum")
    for pair in range(8):
        result={}
        for name in (["k","rust"] if pair%2 else ["rust","k"]):
            binary=program+"_"+name
            # A small launcher avoids inheriting Python's high water
            # memory use between fork and exec. Both platforms run the
            # same benchmark executable and report process peak in KiB.
            darwin=sys.platform=="darwin"
            options=["-l"] if darwin else ["-f","%M"]
            sample=subprocess.run(["time",*options,"./"+binary],text=True,
                                  capture_output=True,check=True)
            peak=(int(re.search(r"(\d+)\s+maximum resident set size",sample.stderr)[1])//1024
                  if darwin else int(sample.stderr.strip().splitlines()[-1]))
            result[name]=sample.stdout.strip().split()+[str(peak)]
        r,k=result["rust"],result["k"]
        assert r[1]==k[1]
        if pair: print(",".join([str(pair),r[0],k[0],r[2],k[2],k[1]]),flush=True)
