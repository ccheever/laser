"""Volatile vector registers. Darwin Arm64, LLP 0049.016.006."""
import csv
import hashlib
import json
from pathlib import Path
import random
from statistics import median
import sys

import edges
from compare import HERE, digest, m, r, run

SIZES = (*range(32, 48, 2), 256, 2048, 2062, 262144, 262158)
TRIALS = range(16)
PROBE = ("reuse", "distinct", "hand", "reuse")
BASE = ["speed.c", "hand.s"]


def driver(routes):
    # The first four probe pairs share a page offset. All sixteen
    # pairs straddle a page on the timed sizes. The trial repeats this
    # design and also uses the original offsets near the array starts.
    code = edges.driver(tuple(x+"_apply" for x in routes), SIZES)
    for original, replacement in [
        ("_Alignas(64)", "_Alignas(16384)"),
        ("FULL+32", "FULL+4096"),
        ("src+4+(off&3), *y=dst+4+((off>>2)&3)",
         "src+2044+(off&3), *y=dst+2044+(((off>>2)+off)&3)"),
    ]:
        assert original in code
        code = code.replace(original, replacement)
    if routes != PROBE:
        code = code.replace("src+2044+", "src+(off<16 ? 2044 : 4)+")
        code = code.replace("dst+2044+", "dst+(off<16 ? 2044 : 4)+")
    return code


def groups(name):
    # The tail, including pointer semantics and all branch targets,
    # stays as written. Only the body before the counter changes.
    template = (HERE/"hand.s").read_text().replace("_hand_apply", "_"+name+"_apply")
    before, rest = template.split("Lloop:\n")
    after = rest[rest.index("    subs    w3"):]
    lines = []
    for index, regs in enumerate(((2, 3, 4, 5), (2, 3, 4, 5) if name == "reuse" else (6, 7, 16, 17))):
        def transfers(op, pointer):
            for j in (0, 2):
                lines.append(f"    {op} q{regs[j]}, q{regs[j+1]}, [x{pointer}, #{64*index+16*j}]")
        transfers("ldp", 0)
        for reg in regs:
            lines.append(f"    add v{reg}.4s, v{reg}.4s, v0.4s")
        for reg in regs:
            lines.append(f"    eor v{reg}.16b, v{reg}.16b, v1.16b")
        transfers("stp", 2)
    lines.extend(["    add x0, x0, #128", "    add x2, x2, #128"])
    return before+"Lloop:\n"+"\n".join(lines)+"\n"+after


# Generate controls by varying the names and the point of the first
# store in one K body. The two constants, tails and ABI stay fixed.
LOW = ("fold", "next_pair", "third", "fourth")
HIGH = ("fifth", "sixth", "seventh", "eighth")
SCHEDULES = {
    "low": LOW*2, "high": HIGH*2, "both": LOW+HIGH,
    "late": LOW*2, "upper": HIGH*2, "live": LOW+HIGH, "windows": LOW+HIGH,
}
TRIAL = (*SCHEDULES, "safe", "vector", "matched", "hand", "live")
PROGRAMS = ["staged.in", "entry.lsrk", "audit.rs", "edges.rs", "bank.rs"]
COMPARISONS = [
    ("high","low"), ("both","low"), ("upper","late"), ("late","low"),
    ("live","late"), ("live","both"), ("windows","live"), ("live","low"),
    ("live","safe"), ("live","vector"), ("live","matched"), ("live","hand"), ("live","repeat"),
]


def program(name):
    import re
    pattern = SCHEDULES[name]
    code = (HERE/"staged.in").read_text()
    if HIGH[0] in pattern:
        bindings = "".join(f"  unsafe asm arm64 bind {op}(v0=v{reg})\n"
                           for op,reg in zip(HIGH, (16,17,30,31)))
        code = code.replace("  facets", bindings+"  facets", 1)
    before, body = code.split("    invariant i<=input.len\n")
    body, tail = body.split("    i=i+16\n")
    ops = iter(pattern)
    body = re.sub(r"(?<==)(fold|next_pair|third|fourth)\(", lambda _:next(ops)+"(", body)
    assert not list(ops)
    if name in ("late","upper","live","windows"):
        lines = body.splitlines(keepends=True)
        assert len(lines)==24
        body = "".join(lines[:4]+lines[12:16]+lines[4:12]+lines[16:])
    if name == "windows":
        def local(match):
            at = "src" if match[1]=="input" else "dst"
            return at+"["+(match[2] or "0")+"]"
        body = re.sub(r"(input|output)\[i(?:\+(\d+))?\]", local, body)
        body = "    let src=input.tail(i)\n    let dst=output.tail_mut(i)\n"+body
    return before+"    invariant i<=input.len\n"+body+"    i=i+16\n"+tail


def checked(w, name, link=False):
    import os
    import subprocess
    d = w/name
    if not link:
        d.mkdir()
        (d/"entry.lsrk").write_bytes((HERE/"entry.lsrk").read_bytes())
        (d/"ops.lsrk").write_text(program(name))
    out = "linked" if link else "native"
    ops = ["ops."+x for x in SCHEDULES[name]]
    selected = list(dict.fromkeys(ops))+["ops.tail_pair","ops.next_tail"]
    cmd = [os.environ["LASER"], "build", "entry.lsrk", "--release", "--prove-asm",
           "--asm-only", ",".join(selected), "--symbol-prefix", name+"_",
           "--codegen-group", "ops,entry", "--inline-edge", "entry.apply=ops.run",
           "--require-loop-words", "entry.apply="+"+".join(ops)+"@56",
           "--emit-abi", out, "--static-lib", out+"/lib.a", "--json"]
    if link:
        cmd.extend(["--require-linked-entries", str(w/"first0")])
    p = subprocess.run(cmd, cwd=d, text=True, capture_output=True)
    if p.returncode:
        raise RuntimeError(f"{name}: {p.stderr}")
    info = json.loads(p.stdout)
    assert not info["caller_verified"] and not info["linked_verified"]
    native = info["native"]
    evidence = native["loop_words"]
    assert [x["provider"] for x in evidence["packets"]] == ops
    if link:
        assert digest(d/"native/lib.a")==digest(d/"linked/lib.a")
    return name, evidence["instructions"], digest(d/out/"lib.a")


def batch(w, link=False):
    from concurrent.futures import ThreadPoolExecutor
    with ThreadPoolExecutor(max_workers=4) as workers:
        results = [workers.submit(checked,w,name,link) for name in SCHEDULES]
        for job in results:
            print(*job.result(), flush=True)


def kernels(w):
    batch(w)
    (w/"entry.h").write_bytes((w/"low/native/entry.h").read_bytes())
    (w/"laser_rt.h").write_bytes((w/"low/native/laser_rt.h").read_bytes())
    libs = [name+"/native/lib.a" for name in SCHEDULES]
    for src in ("audit","edges","bank"):
        run(w, "rustc", "--edition=2024", "--crate-type=lib", "--emit=obj", "-Copt-level=3",
            "-Ctarget-cpu=native", "-Cpanic=abort", HERE/(src+".rs"), "-o", src+".o")
        libs.append(src+".o")
    return libs


def verify(w):
    import re
    with (w/"linked.csv").open() as f:
        rows = list(csv.DictReader(f))
    listing = run(w, "llvm-objdump", "-d", "first0")
    names = [o+str(i) for o in r.ORDERS for i in r.LINKS]
    sections = {}
    for name in names:
        image = w/name
        base, size, offset = edges.linked.text_section(image)
        sections[name] = base, image.read_bytes()[offset:offset+size]
    for name in SCHEDULES:
        info = json.loads((w/name/"linked/selection.json").read_text())["native"]
        entry, = info["linked_entries"]["entries"]
        symbol = "_"+name+"_apply"
        assert entry["symbol"] == symbol and entry["policy"] == "call_free"
        spans = [x for x in rows if x["symbol"]==symbol]
        assert [s["exe"] for s in spans] == names
        assert int(spans[0]["address"],16)==entry["address"]
        bodies = set()
        for s in spans:
            base, text = sections[s["exe"]]
            at = int(s["address"],16)-base
            assert 0 <= at <= len(text)-entry["bytes"] and int(s["bytes"])>=entry["bytes"]
            bodies.add(text[at:at+entry["bytes"]])
        body, = bodies
        lines = dict((int(addr,16)-entry["address"], (word,op,args)) for addr,word,op,args in
                     re.findall(r"(?m)^([0-9a-f]+): (\w{8})\s+([\w.]+)[ \t]+(.*)$", listing))
        offsets = info["loop_words"]["byte_offsets"]
        assert offsets == list(range(min(offsets),max(offsets)+4,4))
        loop = [lines[i] for i in offsets]
        assert all(int(word,16)==int.from_bytes(body[i:i+4],"little")
                   for i,(word,_,_) in zip(offsets,loop))
        ops = [op for _,op,_ in loop]
        print(name, entry["bytes"], hashlib.sha256(body).hexdigest(), "loop",len(loop),
              "vector copies",ops.count("mov.16b"),"first store",ops.index("stp"), flush=True)
        if name in ("live","windows"):
            # Complete inner loop. Demand eight destination registers
            # in actual XOR and STP words, without any extra operation.
            assert ops == ["ldp","add.4s","eor.16b","add.4s","eor.16b"]*4 + \
                          ["stp"]*4 + ["sub","add","add","cmp","b.hi"]
            dst = [int(a,16)%32 for a,op,_ in loop if op=="eor.16b"]
            stores = [i for a,op,_ in loop if op=="stp" for i in (int(a,16)%32,(int(a,16)>>10)%32)]
            assert dst == stores == [0,3,4,5,16,17,30,31]
            # Decode both pair fields, the Q width, offset form, base
            # and signed 16-byte displacement from the actual image.
            bases = []
            for op, opcode in [("ldp",0xad400000), ("stp",0xad000000)]:
                pairs = [int(a,16) for a,label,_ in loop if label==op]
                assert all(a & 0xffc00000 == opcode for a in pairs)
                assert [reg for a in pairs for reg in (a%32,(a>>10)%32)] == dst
                assert [(a>>15)%128 for a in pairs] == [124,126,0,2]
                base, = {(a>>5)%32 for a in pairs}
                bases.append(base)
            assert len(set(bases)) == 2
            advances = [int(a,16) for a,op,_ in loop if op=="add"]
            assert sorted(advances)==sorted(0x91020000+33*b for b in bases)
            assert all("sp" not in args for _,_,args in loop)
        if name=="late":
            assert ops.count("mov.16b")==4


def inputs(routes):
    files = BASE if routes == PROBE else BASE + PROGRAMS
    return dict(sources={f:digest(HERE/f) for f in files}, routes=list(routes),
                driver=hashlib.sha256(driver(routes).encode()).hexdigest())


def prepare(w, routes):
    w.mkdir()
    if routes == PROBE:
        (w/"entry.h").write_text("""#include <stdint.h>
typedef struct { const uint64_t *ptr; uint32_t len; } LaserSliceU64;
typedef struct { uint64_t *ptr; uint32_t len; } LaserMutSliceU64;
""")
        libs = ["reuse.o", "distinct.o"]
        for name in PROBE[:2]:
            (w/(name+".s")).write_text(groups(name))
            run(w, "clang", "-c", name+".s", "-o", name+".o")
    else:
        libs = kernels(w)
    link(w, routes, libs)


def link(w, routes, libs):
    run(w, "clang", "-c", HERE/"hand.s", "-o", "hand.o")
    (w/"driver.c").write_text(driver(routes))
    run(w, "clang", "-O3", "-mcpu=native", "-std=c11", "-Wall", "-Wextra", "-Werror",
        "-DAUDIT", "-c", "driver.c", "-o", "driver.o")
    arms = tuple(x+"_apply" for x in routes)
    ids = {}
    with (w/"linked.csv").open("x") as out:
        print("exe,symbol,address,bytes,sha256", file=out)
        for order in r.ORDERS:
            names = ["_"+a for a in arms[:-1]]
            if order == "last":
                names.reverse()
            (w/"order").write_text("_pad\n"+"\n".join(names)+"\n")
            placements = {n:set() for n in names}
            for i in r.LINKS:
                exe = w/(order+str(i))
                (w/"pad.s").write_text(f".text\n.globl _pad\n.no_dead_strip _pad\n_pad:\n.space {4+32*i}\n")
                run(w, "clang", "-Wl,-order_file,order", "-Wl,-dead_strip", "pad.s",
                    "driver.o", *libs, "hand.o", "-o", exe)
                pos = edges.inspect(w, exe, out, arms, ())
                assert sorted(pos, key=pos.get) == names
                for n, addr in pos.items():
                    placements[n].add(addr%128)
                run(w, exe)
                ids[exe.name] = digest(exe)
            assert all(len(v)==4 for v in placements.values()), placements
    ids["linked.csv"] = digest(w/"linked.csv")
    if routes != PROBE:
        batch(w, True)
        verify(w)
    (w/"objects.json").write_text(json.dumps(dict(**inputs(routes), files=ids), indent=2)+"\n")


def manifest(w, routes):
    obj = json.loads((w/"objects.json").read_text())
    for k, v in inputs(routes).items():
        assert obj[k] == v, k
    return obj


def measure(w, routes):
    obj = manifest(w, routes)
    for file, expected in obj["files"].items():
        assert digest(w/file) == expected
    jobs = [(o,i) for o in r.ORDERS for i in r.LINKS]
    rng = random.Random(145)
    with (w/"samples.csv").open("x") as out:
        print("order,link,trial,n,pass,arm,reps,elapsed", file=out)
        for t in rng.sample(list(TRIALS), len(TRIALS)):
            for o,i in rng.sample(jobs, len(jobs)):
                lines = run(w, w/(o+str(i)), str(t)).splitlines()
                assert len(lines) == len(SIZES)*2*len(routes)
                for line in lines:
                    print(o, i, t, line, sep=",", file=out)
    obj["files"]["samples.csv"] = digest(w/"samples.csv")
    (w/"objects.json").write_text(json.dumps(obj, indent=2)+"\n")


def report(w, routes):
    obj = manifest(w, routes)
    for file in ("linked.csv","samples.csv"):
        assert digest(w/file) == obj["files"][file]
    data = {}
    with (w/"samples.csv").open() as f:
        for row in csv.DictReader(f):
            n = int(row["n"])
            key = n, row["order"], int(row["link"]), int(row["trial"]), int(row["arm"]), int(row["pass"])
            reps = int(row["reps"])
            assert key not in data and reps == (4194304 if n>=262144 else 16777216)//n
            data[key] = int(row["elapsed"])/reps
    assert len(data) == len(SIZES)*len(r.ORDERS)*len(r.LINKS)*len(TRIALS)*len(routes)*2
    print("words,order,a,b,a_ns,b_ns,a_over_b,lower,upper,joint_lower,joint_upper")
    r.TRIALS = TRIALS
    labels = routes[:-1]+("repeat",)
    pairs = [("reuse","distinct"),("distinct","hand"),("reuse","hand"),("reuse","repeat")]
    if routes != PROBE:
        pairs = COMPARISONS
    for n in SIZES:
        for o in r.ORDERS:
            def means(a):
                return [[(data[n,o,i,t,a,0]+data[n,o,i,t,a,1])/2 for t in TRIALS] for i in r.LINKS]
            values = {a:means(index) for index,a in enumerate(labels)}
            times = {a:median(x for row in v for x in row) for a,v in values.items()}
            for a,b in pairs:
                ratios = [[x/y for x,y in zip(xs,ys)] for xs,ys in zip(values[a],values[b])]
                print(n,o,a,b,f"{times[a]:.4f}",f"{times[b]:.4f}",
                      *(f"{v:.5f}" for v in (*m.interval(ratios), *r.joint(ratios))),sep=",")


if __name__ == "__main__":
    if not __debug__ or len(sys.argv)!=4:
        raise SystemExit("bank.py probe|trial prepare|measure|report DIRECTORY (assertions required)")
    routes = {"probe":PROBE, "trial":TRIAL}[sys.argv[1]]
    if routes == TRIAL:
        TRIALS = range(32)
    {"prepare":prepare, "measure":measure, "report":report}[sys.argv[2]](Path(sys.argv[3]).resolve(),routes)
