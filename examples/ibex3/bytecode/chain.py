"""LLP 0046.039. Check the linked, contiguous reverse loop on Darwin Arm64."""
import argparse
import csv
import json
from pathlib import Path
import random
import re
import shutil
import subprocess
import tempfile

from live import HERE, LASER, encoding, observe, require, retain, summary
from words import FLAGS
from prove import require_body

# Matched C ABI. Each access copies 16 bytes without adding an alignment
# promise. The compiler owns the schedule and physical registers.
VECTOR = r"""#include "chain.h"
#include <string.h>
typedef uint64_t PairVector __attribute__((vector_size(16)));
uint32_t vector_run(LaserSliceU64 defs, LaserSliceU64 uses, LaserMutSliceU64 incoming,
                    LaserMutSliceU64 after, uint64_t *out_ret) {
    uint32_t n=defs.len;
    if ((n&3) || uses.len!=n || incoming.len!=n || after.len!=n) {
        *out_ret=0;
        return LASER_OK;
    }
    PairVector p[2]={{0},{0}};
    while(n>=4){
        n-=4;
        for(unsigned j=0;j<2;j++){
            uint32_t i=n+2*j;
            PairVector kill,u;
            memcpy(&kill,defs.ptr+i,16);
            memcpy(&u,uses.ptr+i,16);
            PairVector m=p[j]&~kill;
            p[j]=m|u;
            memcpy(after.ptr+i,&m,16);
            memcpy(incoming.ptr+i,&p[j],16);
        }
    }
    *out_ret=1;
    return LASER_OK;
}
"""


def sources():
    src=(HERE/"carry.lsrk").read_text().split("const NONE:")[0]
    run=src[src.index("@export_abi"):]
    scalar=run[:run.index("    let row=")]
    for j,x in enumerate("pqrs"):
        at="i" if j==0 else f"i+{j}"
        scalar+=f"    let m{j}={x}&(defs[{at}]^0xffffffffffffffff)\n"
        scalar+=f"    {x}=m{j}|uses[{at}]\n    after[{at}]=m{j}\n    incoming[{at}]={x}\n"
    scalar+="  return 1\n"
    indexed=src
    for name in ("after","incoming"):
        indexed=indexed.replace(f"    let {name}Row={name}.tail_mut(i)\n","")
        for j in range(4):
            at="i" if j==0 else f"i+{j}"
            indexed=indexed.replace(f"{name}Row[{j}]",f"{name}[{at}]")
    require("tail_mut" not in indexed and src.count("tail_mut")==2, "review store controls")
    return dict(scalar=scalar,portable=src,indexed=indexed,exact=src)


# @ref LLP 0046.040.007#implementation — freeze the reviewed Clang
# 22.1.8 Darwin Arm64 symbol, including entry, traps and loop, independent
# of the address the linker chooses. The six body words begin at +84.
PIN = ["0x"+s for s in """
d2800008 7200043f 540004c1 6b01007f 54000481 6b0100bf 54000441 6b0100ff
54000401 71001028 54000443 d37d7d0b 910040cc 6f00e401 5280008d 52800028
6f00e400 710011bf 540003e3 8b000169 8b02016a ad400d22 ad401544 4e621c02
4e631c23 4ea41c40 4ea51c61 340002cd 8b0b0089 8b0b018a ad3f8d42 ad000520
110011ad d100818c d1008084 d1008042 d1008000 51001021 71000c3f 54fffd48
52800000 f94003e9 f9000128 d65f03c0 52800028 52800000 f94003e9 f9000128
d65f03c0 52800020 d65f03c0
""".split()]


def check_image(data):
    symbol="_exact_run"
    report=require_body(data,symbol,PIN)
    # A candidate sequence is an in-memory test fixture only. Every
    # modification leaves the six authored words in the expected order.
    for slot,words in [(2,PIN[:2]+[PIN[4]]+PIN[3:]),  # retarget a conditional
                       (13,PIN[:13]+PIN[14:]),           # omit initialization
                       (30,PIN[:30]+[PIN[31]]+PIN[30:]), # insert a store
                       (39,PIN[:39]+PIN[40:]),           # omit the back edge
                       (51,PIN+PIN[21:27])]:             # duplicate the core
        try:
            require_body(data,symbol,words)
        except ValueError as e:
            prefix=f"{symbol}+{4*slot}:" if slot<len(PIN) else f"{symbol}: expected 57 words"
            require(str(e).startswith(prefix),f"unexpected difference at {slot}: {e}")
        else:
            raise ValueError("accepted changed loop")
    print(report)
    return report["address"]


def build(w):
    variants=sources()
    packet=None
    for name,text in variants.items():
        d=w/name
        src=w/"chain.lsrk"
        src.write_text(text)
        args=[LASER,"build",src,"--release","--symbol-prefix",name+"_",
              "--emit-abi",d,"--static-lib",d/"lib.a","--json"]
        if name!="scalar":
            args+=["--portable-blocks" if name=="portable" else "--prove-asm"]
        report=json.loads(subprocess.check_output(args,text=True))
        if name in ("exact","indexed"):
            packet=json.loads(subprocess.check_output([LASER,"query","machine",src,"step","--proof-input"]))
            [selection]=report["assembly"]["selections"]
            require(selection["words"]==encoding(text)==[x["expected_word"] for x in packet["code"]],
                    "independent assembly")
        (w/(name+".rs")).write_text((d/"chain.rs").read_text())
    # Use the same generated Rust adapter for both C implementations.
    (w/"vector.rs").write_text((w/"scalar.rs").read_text().replace("scalar_run","vector_run"))
    (w/"vector.c").write_text(VECTOR)
    subprocess.run(["clang","-std=c11","-O3","-Iscalar","-c","vector.c"],cwd=w,check=True)
    for f in ("chain.rs","pairs.rs"):
        shutil.copy(HERE/f,w)
    images=[]
    addresses=set()
    for order in ("normal","reverse"):
        libs=[str(w/n/"lib.a") for n in variants]+["vector.o"]
        if order=="reverse":
            libs.reverse()
        args=FLAGS+["--cfg",'feature="raw_batches"',"chain.rs","-o",order]
        for lib in libs:
            args+=["-C","link-arg="+lib]
        subprocess.run(args,cwd=w,check=True)
        exe=w/order
        subprocess.run([exe,"check"],check=True)
        for name in ("indexed","exact"):
            print(name,observe(exe.read_bytes(),[packet],"_"+name+"_run")["word_matches"][0]["offsets"])
        addresses.add(check_image(exe.read_bytes()))
        images.append(exe)
    require(len(addresses)==2,"exact loop did not move")
    return images


def lengths():
    ns=[]
    with (HERE/"runs.csv").open() as f:
        for row in csv.DictReader(f):
            ns.extend([int(row["rows"])]*int(row["runs"]))
    require(len(ns)==1684 and sum(ns)==14287,"fallthrough census")
    random.Random(46).shuffle(ns)
    return list(map(str,ns))


def time(images,path):
    ns=lengths()
    rows=[]
    for i in range(9):
        for exe in images[::1 if i%2==0 else -1]:
            for line in subprocess.check_output([exe,str(i),*ns],text=True).splitlines():
                tag,*parts=line.split()
                require(tag=="ns" and parts[2]==str(i),line)
                rows.append([exe.name,*parts])
    require(len(rows)==9*3*2*9*12,"chain timing coverage")
    retain(path,rows)
    summary(rows)


if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--csv",type=Path)
    with tempfile.TemporaryDirectory() as wd:
        args=parser.parse_args()
        images=build(Path(wd))
        if args.csv:
            time(images,args.csv)
