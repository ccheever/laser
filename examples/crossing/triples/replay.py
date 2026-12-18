"""Reproduce the paired-view experiment in an empty directory on Darwin arm64."""
import csv
from hashlib import sha256
import json
import os
from pathlib import Path
import random
import re
from statistics import median
import subprocess
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0,str(HERE.parent/"pyramid"))
import linked
sys.path.insert(0,str(HERE.parent/"bitmap"/"wide"))
from paired_bitmap import ratio

K = {"ochre":"ochre/src","basic":"ochre/control","fixed":"ochre/selected",
     "fused":"fused","short":"short"}
BLOCKS = {"fixed":"patch.product"}
NAMES = [*K,"sable","m1","coral"]
SIZES = [1,2,3,5,6,11,16,17,18,341,4096,32768]
TRIALS = range(36)
ORDERS = ["first","last"]
LINKS = range(4)


def run(d,*args):
    return subprocess.check_output(args,cwd=d,text=True)


def digest(p):
    return sha256(p.read_bytes()).hexdigest()


def emit(d,name,image=None):
    output = name+("-linked" if image else "")
    policy = ["--prove-asm","--asm-only",BLOCKS[name]] if name in BLOCKS else ["--portable-blocks"]
    if image:
        policy += ["--require-linked-entries",image]
    doc = json.loads(run(d,os.environ["LASER"],"build",HERE/K[name]/"client.lsrk",
        "--release",*policy,"--codegen-group","patch,client","--value-result",
        "patch.plain,client.score","--value-calls","--inline-edge","value:client.score=value:patch.plain",
        "--require-object-leaf","patch.value_plain,client.value_score","--symbol-prefix",name+"_",
        "--emit-abi",output,"--static-lib",output+"/lib.a","--json"))
    assert not doc["caller_verified"] and not doc["linked_verified"]
    report = doc["native"]
    assert [s["value_assignments"] for s in report["inline_edges"]]==[2]
    if image:
        assert digest(d/output/"lib.a")==digest(d/name/"lib.a")
        entries = report["linked_entries"]["entries"]
        assert len(entries)==2 and all(e["policy"]=="call_free" for e in entries)
    (d/(output+".json")).write_text(json.dumps(doc)+"\n")


def build(d):
    d.mkdir()
    for name in K:
        emit(d,name)
        lib=d/name/"lib.a"
        assert run(d,"llvm-ar","t",lib).strip()=="laser.group.o"
        (d/(name+".o")).write_bytes(subprocess.check_output(["llvm-ar","p",lib,"laser.group.o"]))
    for name,cpu in [("sable","native"),("m1","apple-m1")]:
        rust=(HERE/"sable/rust.rs").read_text()
        if name=="m1":
            rust=rust.replace("sable_","m1_")
        (d/(name+".rs")).write_text(rust)
        run(d,"rustc","--edition=2024","-Ctarget-cpu="+cpu,"-Copt-level=3","-Cpanic=abort",
            "--crate-name",name,"--crate-type=lib","--emit=obj="+name+".o",name+".rs")
    run(d,"clang","-arch","arm64","-c",HERE/"coral/coral.S","-o","coral.o")
    run(d,"clang","-O3","-mcpu=native","-std=c11","-Wall","-Wextra","-Werror","-c",
        HERE/"check.c","-o","check.o")


def symbols(d,image):
    listing=run(d,"llvm-nm","-n",image)
    return {k:int(a,16) for a,k in re.findall(r"(?m)^([0-9a-f]+) T (_\w+)$",listing)}


def section(image):
    address,n,start=linked.text_section(image)
    return address,image.read_bytes()[start:start+n]


def prepare(d,resolve=None):
    objects={}
    for name in NAMES:
        obj=name+".o"
        relocs=run(d,"llvm-objdump","-r",obj)
        base,data=section(d/obj)
        names=symbols(d,obj)
        assert len(names)==(4 if name in K else 3)
        assert base==min(names.values())
        if "RELOCATION RECORDS FOR [__text]" in relocs:
            assert resolve is not None
            data=resolve(name,names,data,relocs)
        objects[name]=(names,data)
    ids={}
    with (d/"images.csv").open("w") as out:
        print("exe,object,address,bytes,text_sha256",file=out)
        for order in ORDERS:
            names=NAMES if order=="first" else NAMES[::-1]
            for i in LINKS:
                # Preserve the assembly author's 64-byte alignment.
                # Shift the K and Rust objects in steps of 16 bytes.
                before=[]
                for name in names:
                    pad=name+".s"
                    (d/pad).write_text(f".text\n.p2align 6\n.globl _pad_{name}\n_pad_{name}:\n.space {4+i*16}\n")
                    before.extend([pad,name+".o"])
                key=order+str(i)
                run(d,"clang","check.o",*before,"-o",key)
                addresses=symbols(d,key)
                start,linked_bytes=section(d/key)
                locations=[]
                for name in names:
                    syms,code=objects[name]
                    pc,={addresses[s]-off for s,off in syms.items()}
                    assert pc%64==(0 if name=="coral" else 4+i*16), (name,pc%64)
                    locations.append(pc)
                    assert linked_bytes[pc-start:pc-start+len(code)]==code,name
                    print(key,name,hex(pc),len(code),sha256(code).hexdigest(),sep=",",file=out)
                assert locations==sorted(locations)
                result=run(d,d/key).strip()
                assert result=="12677 cases",result
                ids[key]=digest(d/key)
                print(key,result)
    for name in K:
        emit(d,name,d/"first0")
    ids["images.csv"]=digest(d/"images.csv")
    (d/"objects.json").write_text(json.dumps(ids,indent=2)+"\n")


def measure(d):
    ids=json.loads((d/"objects.json").read_text())
    jobs=[(o,i) for o in ORDERS for i in LINKS]
    assert set(ids)=={"images.csv"}|{o+str(i) for o,i in jobs}
    for key,h in ids.items():
        assert digest(d/key)==h
    rng=random.Random(147)
    with (d/"samples.csv").open("x") as out:
        print("order,link,trial,triples,arm,ns",file=out)
        for t in rng.sample(list(TRIALS),len(TRIALS)):
            for o,i in rng.sample(jobs,len(jobs)):
                data=run(d,d/(o+str(i)),str(t)).splitlines()
                assert len(data)==len(SIZES)*18
                for line in data:
                    print(o,i,t,line,sep=",",file=out)
    ids["samples.csv"]=digest(d/"samples.csv")
    (d/"objects.json").write_text(json.dumps(ids,indent=2)+"\n")

def report(d, extra=()):
    ids=json.loads((d/"objects.json").read_text())
    for file in ("images.csv","samples.csv"):
        assert digest(d/file)==ids[file]
    cells={}
    with (d/"samples.csv").open() as src:
        for r in csv.DictReader(src):
            key=int(r["triples"]),r["order"],int(r["link"]),int(r["trial"])
            row=cells.setdefault(key,{})
            ns=float(r["ns"])
            assert r["arm"] not in row and 0<ns<float("inf")
            row[r["arm"]]=ns
    assert len(cells)==len(SIZES)*len(ORDERS)*len(LINKS)*len(TRIALS)
    plain="ochre_value_plain"
    score="ochre_value_score"
    pairs=[(plain,b) for b in ("basic_value_plain","sable_plain","m1_plain","coral_plain")]
    pairs += [(score,b) for b in ("basic_value_score","sable_score","sable_tuned",
                 "m1_score","m1_tuned","coral_score","coral_tuned","repeat")]
    pairs += [("fixed_value_plain",plain),("fixed_value_score",score)]
    pairs += [(a,b) for a in ("fused_value_score","short_value_score")
              for b in (score,"sable_tuned","coral_tuned")]
    pairs.extend(extra)
    names={arm for p in pairs for arm in p}
    assert len(names)==18
    print("triples,order,a,b,a_ns,b_ns,delta_ns,ratio,lo,hi,link0,link1,link2,link3")
    for n in SIZES:
        for order in ORDERS:
            data=[[cells[n,order,i,t] for t in TRIALS] for i in LINKS]
            assert all(s.keys()==names for row in data for s in row)
            times={a:median(s[a] for row in data for s in row) for a in names}
            for a,b in pairs:
                diff=median(median(s[a]-s[b] for s in row) for row in data)
                place=[median(s[a]/s[b] for s in row) for row in data]
                values=[times[a],times[b],diff,*ratio(data,a,b),*place]
                print(n,order,a,b,*(f"{v:.5f}" for v in values),sep=",")


if __name__=="__main__":
    if not __debug__ or len(sys.argv)!=3:
        raise SystemExit("replay.py build|prepare|measure|report DIRECTORY")
    {"build":build,"prepare":prepare,"measure":measure,"report":report}[sys.argv[1]](
        Path(sys.argv[2]).resolve())
