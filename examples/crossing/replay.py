"""Darwin Arm64 implementation trial. Keep the two freeze points separate."""
import argparse
import csv
import hashlib
import json
import os
from pathlib import Path
import random
import shutil
from statistics import median
import struct
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
EXAMPLES = HERE.parent
STARTS = Path(os.environ.get("STARTS", EXAMPLES/"starts")).resolve()
ALTERNATE = STARTS.parent/"alternate"
LASER = Path(os.environ.get("LASER", EXAMPLES.parent/"target/release/laser")).resolve()
PY = [sys.executable, "-B"]
LANES = ["tide", "tide2", "values", "assembly", "spec", "open"]
DIGEST = "8ce67c68995fef8ed8f627935c2efc3e3661b8bc353e8536740a946c3b841439"


def log(*a):
    print(*a, file=sys.stderr, flush=True)


def run(*args, data=None, reject=False, cwd=None):
    p = subprocess.run(args, input=data, cwd=cwd, capture_output=True, timeout=90)
    if reject:
        if p.returncode < 1 or b"Traceback" in p.stderr:
            raise ValueError(f"expected clean refusal {args} {p.stderr[:120]}")
        log("refusal", (p.stderr or p.stdout).decode().strip()[:125])
    elif p.returncode:
        raise RuntimeError(f"{args} {p.returncode} {p.stderr[:800]} {p.stdout[:200]}")
    return p.stdout.decode()


def solve_input(path):
    data = path.read_bytes()
    if hashlib.sha256(data).hexdigest() != DIGEST:
        raise ValueError("use the 765 cases from the placed solver trial")
    result = bytearray()
    for i, line in enumerate(data.splitlines(),1):
        left, right = line.split(b" => ")
        args = list(map(json.loads,left.split()))
        answer, x, y = map(json.loads,right.split())
        limit = args.pop()
        app = 1 if 47 <= i <= 325 else 2 if 326 <= i <= 521 else 0
        if not 0 < answer < limit:
            app = 0
        if app and (any(args[4]) or any(args[5])):
            raise ValueError("timed outputs must start at zero")
        result.extend(struct.pack("<IQQ",app,limit,answer))
        for kind, a, b in zip("IIQQQQ",args,[*args[:4],x,y]):
            result.extend(struct.pack("<I",len(a)))
            for buf in (a,b):
                result.extend(struct.pack("<"+kind*len(a),*buf))
    return result


def braid_input(work):
    run("rustc","--edition=2024","-O",HERE/"oracle.rs","-o",work/"oracle")
    text = run(work/"oracle")
    (work/"braid.cases").write_text(text)
    data = bytearray()
    for line in text.splitlines():
        x, arrow, n, y = line.split()
        if arrow != "=>":
            raise ValueError(line)
        x, y = json.loads(x), json.loads(y)
        data.extend(struct.pack("<IQ"+"Q"*(2*len(x)),len(x),int(n),*x,*y))
    return data


def k_placement(work):
    run(LASER,"check",HERE/"paired.lsrk")
    bad = work/"overlap.lsrk"
    bad.write_text((HERE/"paired.lsrk").read_text().replace("data.take_mut(k)","data.take_mut(k+1)"))
    p = subprocess.run([LASER,"check",bad],capture_output=True,text=True)
    if p.returncode!=1 or "LSR1003" not in (p.stdout+p.stderr):
        raise ValueError("overlapping siblings must still conflict")
    body = (HERE/"braid.lsrm").read_text()
    swap = body.replace("a = x9","a = x12").replace("b = x12","b = x9")
    for tag, code in [("placed",body), ("swapped",swap), ("conflict",body.replace("x12","x9"))]:
        path = work/(tag+".lsrm")
        path.write_text(code)
        args = (HERE/"braid.lsrk",path)
        report = json.loads(run(LASER,"query","region",*args,"--json",reject=tag=="conflict"))
        if tag=="conflict":
            if "cannot mix" not in report["error"]:
                raise ValueError(report)
            continue
        r = json.loads(run(LASER,"test-region",*args,"--replay",work/"braid.cases",
                           "--caller","checked","--exact-body","--json"))
        if not (r["passed"] and r["test_only"] and r["direct_site_checked"]
                and r["region_calls"]==3288 and r["direct_linked_words"]==19):
            raise ValueError(r)
        log("K",tag,r["direct_leaf_blake3"])


def build_controls(work, matched, joined=False):
    source = (EXAMPLES/"ibex3/bytecode/carry.lsrk").read_text()
    if joined:
        source += "\n"+(HERE/"splits/joined.lsrk").read_text()
    (work/"k.lsrk").write_text(source)
    report = run(LASER, "build", work/"k.lsrk","--release","--prove-asm",
        "--emit-abi",work/"k","--static-lib",work/"k/ordinary.a","--symbol-prefix","laser_",
        "--json",cwd=work)
    if json.loads(report)["assembly"]["mode"]!="model_equivalence":
        raise ValueError("K selection changed")
    flags = ["-DJOINED"] if joined else []
    run("clang","-O3","-std=c11","-Wall","-Wextra","-Werror",*flags,"-Ik","-c",HERE/"driver.c",
        "-o","driver.o",cwd=work)
    shutil.copyfile(STARTS/"controls/rust.rs",work/"rust.rs")
    if matched:
        run("patch","-f","-p1","-i",HERE/"matched.patch",cwd=work)
    run("rustc","+1.99.1","--edition=2024","-O","-C","panic=abort","-C","codegen-units=1",
        "--crate-type","lib","--emit=obj",work/"rust.rs","-o",work/"rust.o")
    run("clang","-c",STARTS/"controls/expert.s","-o",work/"expert.o")
    return [work/f for f in ("k/ordinary.a","rust.o","expert.o")]


def compiler(work, name):
    base = name.split("-")[0]
    origin = ALTERNATE/"tide" if base=="tide" else STARTS/base
    folder = work/name
    shutil.copytree(origin,folder,ignore=shutil.ignore_patterns("__pycache__"))
    if name=="open-adjacent":
        src = folder/"public.src"
        public = src.read_text().split("fn solve(",1)[0]
        src.write_text(public+(HERE/"open/adjacent.src").read_text())
    if name.endswith("-second"):
        bundle = HERE/base
        run("patch","-f","-p1","-i",bundle/"second.patch",cwd=folder)
        for file in [*bundle.glob("*"), *bundle.glob("examples/*")]:
            if file.suffix in (".src",".py"):
                shutil.copyfile(file,folder/file.relative_to(bundle))
        log(run(*PY,"test.py",cwd=folder)[-350:])
        suite = "second_test.py" if base=="spec" else "test_placement.py"
        log(run(*PY,suite,cwd=folder)[-350:])
    return folder


def braid(work, folder, inputs):
    name = folder.name
    base = name.split("-")[0]
    tide = name=="tide"
    for tag in ["plain","placed","swapped","conflict"]:
        src = HERE/base/(tag+".src")
        obj = folder/(tag+".o")
        exe = folder/(tag+".out")
        reject = tag=="conflict" or (tag!="plain" and base!="open" and name!="spec-second")
        build = ["tide.py","build",src,"-o",obj] if tide else ["build.py",src,obj]
        run(*PY,*build,cwd=folder,reject=reject)
        if reject:
            if obj.exists():
                raise ValueError("object published on failure")
            continue
        run("clang","-O3","-DBRAID",HERE/"driver.c",obj,"-o",exe)
        check = ["tide.py","check"] if tide else ["check.py"]
        run(*PY,*check,src,exe,cwd=folder)
        run(exe,data=inputs)
        listing = run("llvm-objdump","-d","--disassemble-symbols=_braid",exe)
        if "<_braid>:" not in listing:
            raise ValueError("missing native braid")
        log("braid",name,tag,3288,"ok")
        if tag!="plain":
            log(listing)


def solver(work, folder, controls, inputs):
    src = folder/"public.src"
    obj = folder/"public.o"
    run(*PY,"build.py",src,obj,cwd=folder)
    for order in ("forward","reverse"):
        exe = folder/order
        objects = [obj,*controls]
        if order=="reverse":
            objects.reverse()
        run("clang",work/"driver.o",*objects,"-o",exe)
        run(*PY,"check.py",src,exe,cwd=folder)
        run(exe,data=inputs)
        log("solve",folder.name,order,765,"ok")
        yield folder.name, order, exe


def timings(entrants, inputs, count):
    out = csv.writer(sys.stdout,lineterminator="\n")
    out.writerow(["name","order","process","app","K","rust","expert","repeat","entry"])
    rng = random.Random(491)
    for i in range(count):
        rng.shuffle(entrants)
        for name, order, exe in entrants:
            rows = run(exe,str(i),data=inputs)
            for row in csv.reader(rows.splitlines()):
                out.writerow([name,order,i,*row])
            sys.stdout.flush()


def summarize(file):
    rng = random.Random(492)
    groups = {}
    for row in csv.DictReader(file.open()):
        groups.setdefault((row["name"],row["order"],row["app"]),[]).append(row)
    for k, rows in sorted(groups.items()):
        cells = []
        for a,b in [("entry","K"), ("entry","rust"), ("entry","expert"), ("repeat","K"), ("K","rust")]:
            r = [int(row[a])/int(row[b]) for row in rows]
            boot = sorted(median(rng.choices(r,k=len(r))) for _ in range(4000))
            cells.append(f"{median(r):.3f} [{boot[99]:.3f}, {boot[3899]:.3f}]")
        print("|"," | ".join([*k,*cells]),"|")


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--cases",type=Path)
    p.add_argument("--pairs",type=int,default=0)
    p.add_argument("--summary",type=Path)
    p.add_argument("--second",action="store_true")
    p.add_argument("--tuned",action="store_true")
    p.add_argument("--matched",action="store_true")
    p.add_argument("--k",action="store_true")
    a = p.parse_args()
    if a.summary:
        return summarize(a.summary)
    with tempfile.TemporaryDirectory() as directory:
        work = Path(directory)
        data = braid_input(work)
        if a.k:
            k_placement(work)
        names = ["open","open-adjacent"] if a.tuned else LANES
        dirs = [compiler(work,n) for n in names+(["spec-second","open-second"] if a.second else [])]
        for folder in dirs:
            log("BEGIN",folder.name)
            braid(work,folder,data)
        if a.cases:
            controls = build_controls(work,a.matched)
            graphs = solve_input(a.cases)
            entrants = [entry for f in dirs if f.name!="tide"
                        for entry in solver(work,f,controls,graphs)]
            if a.pairs:
                timings(entrants,graphs,a.pairs)


if __name__=="__main__":
    main()
