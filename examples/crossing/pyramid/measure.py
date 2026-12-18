"""Rebuild all four implementations and time the public interface on Darwin Arm64."""
import argparse
import csv
import hashlib
import json
import math
import os
from pathlib import Path
import random
from statistics import median
import subprocess

HERE = Path(__file__).resolve().parent
TOOLS = {
    "LASER":"4df48b044419abfb14c54ea08cedc5c27379d9a5d13dbd91b3073a01e7d0d2cf",
    "LASER_LEAN_CHECK":"adf4a3a2230b6f9de4113cf46a40d424abd995bad94350214793db3e6830fed2",
}
YUV = {
    "scale_neon64":"d05dfbc226196a9fb4c1c2bbf7a44e18f640095857e464bbd979f29b171ac617",
    "scale_common":"42cbbea8a1f184ccb57c05233bcc1eb1b238ea8962022c6ac81b8482461d9925",
}
SIZES = ((48,32),(640,384),(1920,1088))
ARMS = ("fern","natural","tuned","expert","repeat")
NAMES = ["_"+a+"_"+f for a in ARMS[:3] for f in ("make","read")]
NAMES += ["_expert_make","_ScaleARGBRowDown2Box_NEON","_ScaleARGBRowDown2Box_C"]
ORDERS = ("first","last")
PLACES, TRIALS = range(4), range(20)
LIBS = ["fern/native/lib.a","rust.o","scale_neon64.o","scale_common.o"]


def digest(p):
    return hashlib.sha256(Path(p).read_bytes()).hexdigest()


def run(w,*args):
    return subprocess.check_output(args,cwd=w,text=True)


def build(w,yuv,replication):
    w.mkdir()
    tools = {k:digest(os.environ[k]) for k in TOOLS}
    if not replication and tools!=TOOLS:
        raise ValueError("Different tools. Use --replication in a fresh directory.")
    (w/"tools.json").write_text(json.dumps(dict(tools,replication=replication)))
    for stem,h in YUV.items():
        path=yuv/"source"/(stem+".cc")
        assert digest(path)==h
        run(w,"clang++","-O3","-mcpu=native","-I",yuv/"include","-c",path,"-o",stem+".o")
    run(w,"rustc","--edition=2024","--crate-type=lib","--emit=obj","-Copt-level=3",
        "-Ctarget-cpu=native","-Cpanic=abort",HERE/"rust/pyramid.rs","-o","rust.o")
    fern=w/"fern"
    fern.mkdir()
    for path in (HERE/"fern").glob("*.lsrk"):
        (fern/path.name).write_bytes(path.read_bytes())
    result=run(fern,os.environ["LASER"],"build","pyramid.lsrk","--release","--json",
               "--symbol-prefix","fern_","--emit-abi","native","--static-lib","native/lib.a")
    (w/"build.json").write_text(result)
    run(w,"clang","-O3","-mcpu=native","-std=c11","-Wall","-Wextra","-Werror","-I.",
        "-c",HERE/"driver.c","-o","driver.o")
    run(w,"clang","driver.o",*LIBS,"-Wl,-dead_strip","-o","check")
    log=run(w,w/"check")
    (w/"check.log").write_text(log)
    print(log,end="")
    print("Input and build SHA-256")
    for p in [HERE/"fern/pyramid.lsrk",HERE/"rust/pyramid.rs",*(w/f for f in LIBS)]:
        print(p.name,digest(p))


def link(w):
    with (w/"positions.csv").open("x") as out:
        print("order,link,"+",".join(NAMES),file=out)
        for order in ORDERS:
            positions = {n:set() for n in NAMES}
            names = NAMES if order=="first" else list(reversed(NAMES))
            (w/"order").write_text("_pad\n"+"\n".join(names)+"\n")
            for i in PLACES:
                exe=order+str(i)
                (w/"pad.s").write_text(".text\n.globl _pad\n.no_dead_strip _pad\n_pad:\n.space %d\n" %
                                       (4*(1+4*i)))
                run(w,"clang","-Wl,-order_file,order","-Wl,-dead_strip","pad.s",
                    "driver.o",*LIBS,"-o",exe)
                found={}
                for line in run(w,"llvm-nm","-gU",exe).splitlines():
                    addr,kind,n=line.split()
                    if n in NAMES:
                        assert kind=="T" and n not in found
                        found[n]=int(addr,16)
                assert set(found)==set(names) and sorted(names,key=found.get)==names,found
                for n in NAMES:
                    positions[n].add(found[n]%64)
                print(order,i,*(hex(found[n]) for n in NAMES),sep=",",file=out)
            assert all(len(p)==4 for p in positions.values()),positions


def measure(w):
    rng=random.Random(137)
    with (w/"samples.csv").open("x") as out:
        print("order,link,trial,width,height,reads,pass,arm,ns",file=out)
        for t in rng.sample(list(TRIALS),len(TRIALS)):
            jobs=[(o,p) for o in ORDERS for p in PLACES]
            rng.shuffle(jobs)
            for order,i in jobs:
                rows=run(w,w/(order+str(i)),str(t)).splitlines()
                assert len(rows)==len(SIZES)*2*2*len(ARMS)
                for row in rows:
                    print(order,i,t,row,sep=",",file=out)
            out.flush()


def interval(samples):
    rng=random.Random(137)
    b=sorted(median(median(rng.choices(p,k=len(p))) for p in
                    rng.choices(samples,k=len(samples))) for _ in range(4000))
    return median(map(median,samples)),b[99],b[3899]


def report(path,comparisons=None):
    if comparisons is None:
        comparisons=[("fern",b) for b in ARMS[1:]]+[("tuned","expert")]
    records={}
    with path.open() as f:
        for r in csv.DictReader(f):
            key=(r["order"],int(r["link"]),int(r["trial"]),int(r["width"]),int(r["height"]),int(r["reads"]))
            a=r["arm"],int(r["pass"])
            pair=records.setdefault(key,{})
            ns=float(r["ns"])
            assert a not in pair and ns>0 and math.isfinite(ns)
            pair[a]=ns
    assert len(records)==len(ORDERS)*len(PLACES)*len(TRIALS)*len(SIZES)*2
    def avg(k):
        pair=records[k]
        assert pair.keys()=={(a,p) for a in ARMS for p in (0,1)}
        return {a:(pair[a,0]+pair[a,1])/2 for a in ARMS}
    for count in (64,0):
        for w,h in SIZES:
            for o in ORDERS:
                rows=[[avg((o,i,t,w,h,count)) for t in TRIALS] for i in PLACES]
                print(w,h,count,o,"ns",*(a+"=%.2f"%median(r[a] for p in rows for r in p) for a in ARMS))
                for a,b in comparisons:
                    mid,lo,hi=interval([[r[a]/r[b] for r in p] for p in rows])
                    print(w,h,count,o,a+"/"+b,f"{mid:.6f} [{lo:.6f}, {hi:.6f}] upper<=1:{hi<=1}")


if __name__=="__main__":
    if not __debug__:
        raise RuntimeError("Run with assertions enabled")
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("work",type=Path,nargs="?")
    parser.add_argument("--libyuv",type=Path)
    parser.add_argument("--replication",action="store_true")
    args=parser.parse_args()
    if args.work:
        if not args.libyuv:
            parser.error("pass --libyuv with a source checkout")
        root=args.work.resolve()
        build(root,args.libyuv.resolve(),args.replication)
        link(root)
        measure(root)
    else:
        root=HERE
    report(root/"samples.csv")
