"""@ref LLP 0046.048#trail-rehearsal — private Darwin Arm64 experiment."""
import argparse
import csv
import gzip
from hashlib import sha256
import json
from pathlib import Path
import random
import re
import subprocess
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent/"pyramid"))
import linked

ARMS = ("elm","rain","gale","gold","repeat","extra")
OPS = ("feed","fare")
NAMES = ["_"+a+"_"+f for a in ARMS[:4] for f in OPS]
ORDERS = ("first","last")
LAYOUTS = [(o,p) for o in ORDERS for p in range(2)]
BLOCKS, TRIALS = range(12),range(6)
CC = ["clang","-O3","-mcpu=native"]
FLAGS = [*CC,"-std=c11","-Wall","-Wextra","-Werror"]


def run(w,*args):
    return subprocess.check_output(args,cwd=w,text=True)


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def inputs():
    # Freeze the oracle separately from the independent entries.
    lines = (HERE/"freeze.txt").read_text().splitlines()
    files = {name:digest(HERE/name) for name in ("brief.md","check.c","api.h","time.c","smoke.c")}
    for name,value in files.items():
        assert value+"  "+name in lines, name
    return files


def dispatch(exe,names):
    # Resolve each pointer via the loader's rebase records, not just
    # the names that happened to survive dead stripping.
    symbols = run(exe.parent,"llvm-nm",exe)
    tables = re.findall(r"(?m)^([0-9a-f]+) s _arms$",symbols)
    assert tables, "missing dispatch table"
    fixups = run(exe.parent,"xcrun","dyld_info","-fixups",exe)
    pointers = {int(p,16):int(v,16) for p,v in re.findall(
        r"__DATA_CONST\s+__const\s+(0x\w+)\s+rebase\s+(0x\w+)",fixups)}
    base,_,offset = linked.text_section(exe)
    data = exe.read_bytes()
    for table in tables:
        for i,tag in enumerate(ARMS):
            slot = int(table,16)+24*i
            off = offset+pointers[slot]-base
            assert 0<off<len(data) and data.startswith(tag.encode()+b"\0",off)
            for k,op in enumerate(OPS,1):
                target = "_"+(tag if i<4 else "elm")+"_"+op
                assert pointers[slot+8*k]==names[target],target
    return len(tables)


def arrange(root,objects,order,p):
    pairs = [NAMES[i:i+2] for i in range(0,8,2)]
    groups = pairs if order=="first" else pairs[::-1]
    names = sum(groups,[])
    (root/"order").write_text("_pad\n"+"\n".join(names)+"\n")
    (root/"pad.s").write_text(".text\n.subsections_via_symbols\n.globl _pad\n.no_dead_strip _pad\n"
                              "_pad:\n.space "+str(64+64*p)+"\n")
    exe = root/(order+str(p))
    run(root,*CC,"-Wl,-order_file,order","-Wl,-dead_strip","pad.s","time.o","check.o",
        *objects,"-o",exe)
    found = {n:int(a,16) for a,k,n in map(str.split,run(root,"llvm-nm","-gU",exe).splitlines())
             if k=="T" and n in names}
    assert set(found)==set(names),found
    assert max(found[x] for x in groups[0])<min(found[x] for x in groups[-1]),found
    return exe,found


def build(root,objects,layouts):
    ids=inputs()
    root.mkdir()
    assert len(layouts)==4 and all(a in (0,1) and 0<=b<2**32 for a,b in layouts)
    flags=["-D"+key+"="+",".join(map(str,values)) for key,values in zip(("MAPS","MASKS"),zip(*layouts))]
    for src in ("time","check"):
        run(root,*FLAGS,*flags,"-c",HERE/(src+".c"),"-o",src+".o")
        ids[src+".o"]=digest(root/(src+".o"))
    if not objects:
        run(root,*FLAGS,"-c",HERE/"smoke.c","-o","smoke.o")
        objects=[root/"smoke.o"]
    ids["layouts"]=layouts
    ids["objects"]=[digest(path) for path in objects]
    with (root/"positions.csv").open("x") as pos,(root/"linked.csv").open("x") as out:
        print("exe,"+",".join(NAMES),file=pos)
        print("exe,symbol,address,bytes,sha256",file=out)
        phases={}
        for order,p in LAYOUTS:
            exe,names=arrange(root,objects,order,p)
            print(exe.name,*(hex(names[n]) for n in NAMES),sep=",",file=pos)
            for n in NAMES:
                phases.setdefault((order,n),set()).add(names[n]%256)
            count=dispatch(exe,names)
            wrong=dict(names)
            wrong["_elm_feed"]=names["_gold_feed"]
            try:
                dispatch(exe,wrong)
            except AssertionError as err:
                assert str(err)=="_elm_feed"
            else:
                raise ValueError("misbound feed accepted")
            (root/(exe.name+".dis")).write_text(run(root,"llvm-objdump","-d",exe))
            linked.inspect(exe,dict(names),out=out)
            ids[exe.name]=digest(exe)
            log=run(root,exe)
            assert log.splitlines()==[tag+" 4608 visits ok" for tag in ARMS[:4]],log
            print(exe.name,"tables",count,"ok",flush=True)
        assert all(len(g)==2 for g in phases.values()),phases
    for name in ("positions.csv","linked.csv"):
        ids[name]=digest(root/name)
    (root/"build.json").write_text(json.dumps(ids,indent=2)+"\n")


def collect(root,phase):
    ids=json.loads((root/"build.json").read_text())
    assert all(ids[k]==v for k,v in inputs().items())
    rng=random.Random({"calibrate":186265,"confirm":386711}[phase])
    dst=root/(phase+".csv.gz")
    assert not dst.exists()
    with gzip.GzipFile(str(dst),"xb",mtime=0) as stream:
        stream.write(b"block,order,place,trial,seed,n,family,full,pass,arm,reps,ns\n")
        for block in BLOCKS:
            for trial in rng.sample(list(TRIALS),len(TRIALS)):
                seed=rng.randrange(1,2**32)
                for order,p in rng.sample(LAYOUTS,len(LAYOUTS)):
                    exe=root/(order+str(p))
                    assert ids[exe.name]==digest(exe)
                    rows=run(root,exe,str(trial),str(seed)).splitlines()
                    assert len(rows)==288
                    for row in rows:
                        stream.write(f"{block},{order},{p},{trial},{seed},{row}\n".encode())
            print(phase,block+1,flush=True)


if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root",type=Path)
    parser.add_argument("action",choices=("build","calibrate","confirm"))
    parser.add_argument("inputs",nargs="*",type=Path)
    parser.add_argument("--layout",default="0:0,0:0,0:0,0:0")
    args=parser.parse_args()
    if not __debug__:
        parser.error("run with assertions enabled")
    folder=args.root.resolve()
    if args.action=="build":
        build(folder,[p.resolve() for p in args.inputs],
              [[int(x,0) for x in part.split(":")] for part in args.layout.split(",")])
    else:
        collect(folder,args.action)
