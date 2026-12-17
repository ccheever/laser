"""Darwin Arm64 + CSSC. Compare public calls, including count preparation."""
import argparse
import csv
import hashlib
import json
from pathlib import Path
import random
import re
from statistics import median
import struct
import sys
import tempfile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from replay import LASER, log, run
from splits.compare import DIGEST, RUST

SPLITS = HERE.parent/"splits"


def cases(work):
    run(*RUST, SPLITS/"oracle.rs", "-o", work/"oracle")
    text = run(work/"oracle")
    if hashlib.sha256(text.encode()).hexdigest() != DIGEST:
        raise ValueError("unexpected Rust fixture")
    rows = []
    for line in text.splitlines():
        xs, cut, _, status, ys = line.split()
        before, after = json.loads(xs), json.loads(ys)
        if len(before) != len(after):
            raise ValueError(line)
        rows.append([len(before), int(cut), int(status), *before, *after])
    # An erroneous u32 truncation would pass the cut check here.
    for cut in [1 << 32, (1 << 32)+1]:
        rows.append([2, cut, 2, 7, 8, 7, 8])
    return struct.pack("<Q", len(rows)) + b"".join(struct.pack(f"<{len(r)}Q", *r) for r in rows)


def images(work, aligned, order):
    if run("sysctl","-n","hw.optional.arm.FEAT_CSSC").strip() != "1":
        raise ValueError("the timing adapter requires CSSC")
    for name, src in [("oracle", SPLITS/"oracle.rs"), ("indexed", HERE/"indexed.rs")]:
        align = ["-Cllvm-args=-align-all-functions=6"] if aligned else []
        run(*RUST, *align, "-C", "target-cpu=native", "--cfg", "bench", "-C", "panic=abort",
            "--crate-type", "lib", "--emit=obj", src, "-o", work/(name+".o"))
    run("clang", "-O3", "-std=c11", "-Wall", "-Wextra", "-Werror", "-DTIME_COUNTS",
        "-DTIME_PAIRS", "-c", SPLITS/"run.c", "-o", work/"driver.o")
    for tag in ["two","one","tail","flat"]:
        shared = tag != "two"
        flags = ["-DSHARED"] if shared else []
        source = HERE/"counts.S"
        pick = "--place-arm64=pair_edit,a=x9,b=x12" + (",minlen@w2" if shared else "")
        left, out = 0, 4
        if tag in ("tail", "flat"):
            if order:
                left, out = 0, 0
                source = HERE/"order.S"
                flags = ["-DRIGHT_FIRST"] if tag == "flat" else []
                pick = HERE/("right.lsrm" if tag == "flat" else "left.lsrm")
            else:
                left, out = 8, 0
                flags.append("-D"+tag.upper())
                pick = HERE/"tail.lsrm"
        run("clang", "-march=armv8.5-a+cssc", *flags, "-c", source, "-o", work/(tag+".o"))
        q = json.loads(run(LASER, "query", "region", HERE.parent/"paired.lsrk", pick, "--json"))
        bindings = ["bind w2 = minlen(left,right)"] if shared else [
            "bind w2 = len(left)", "bind w3 = len(right)"]
        expected = [f"bind x{left} = base(left)","bind x1 = base(right)",f"returns x{out}",*bindings]
        if q["diagnostics"] or sorted(s for s in q["entry"] if not s.startswith("place ")) != sorted(expected):
            raise ValueError(q["entry"])
        yield tag, [int(op["word"], 16) for op in q["code"]]


def check(exe, bodies, data, order, aligned):
    symbols = {r[2]:int(r[0],16) for line in run("llvm-nm","-n",exe).splitlines()
               if len(r:=line.split()) == 3 and r[1] in ("T","t")}
    if aligned and any(symbols[name] % 64 for name in ("_rust_pair", "_called_pair", "_index_pair")):
        raise ValueError("Rust entry alignment drift")
    words = {int(pc,16):int(word,16) for pc,word in
             re.findall(r"(?m)^\s*([\da-f]+):\s+([\da-f]{8})\s",run("llvm-objdump","-d",exe))}
    for tag, body in bodies.items():
        start = symbols["_two_counts" if tag == "two" else "_"+tag+"_count"]
        leaf = symbols[f"_{tag}_body"]
        end = symbols[f"_{tag}_end"]
        shared = tag != "two"
        # Check all entry instructions, including branch targets and stack restoration.
        expected = [0x2a0103e1,0xeb01005f,0x54000148 if shared else 0x54000128,
                    0x4b020023,0x8b020c01]
        if shared:
            expected.append(0x1ac36c42)
        reuse = order and tag in ("flat","tail")
        if reuse:
            expected[2] = 0x540002c8
        elif tag == "flat":
            expected[2] = 0x540002e8
            expected.append(0xaa0003e8)
        elif tag == "tail":
            expected[2] = 0x540000c8
            expected += [0xaa0003e8,0x14000009]
        else:
            expected += [0xa9bf7bfd,0x910003fd,0x94000008 if shared else 0x94000009,
                         0xaa0403e0,0xa8c17bfd,0xd65f03c0]
        bad = [0x52800040,0xd65f03c0]
        if reuse or tag == "flat":
            if [words[end],words[end+4]] != bad:
                raise ValueError("flat failure path drift")
        else:
            expected += bad
        distance = 4*len(expected) if reuse or tag == "flat" else 64
        if (leaf % 64 or leaf != start+distance or end != leaf+4*len(body)
                or [words[start+i*4] for i in range(len(expected))] != expected
                or [words[pc] for pc in range(leaf,end,4)] != body):
            raise ValueError(f"linked {tag} drift")
    if run(exe,data=data).strip() != "9102":
        raise ValueError("missing cases")
    log(exe.name, "9102 checked per arm", *(hex(symbols[k]) for k in
        ("_two_counts","_one_count","_rust_pair","_called_pair","_index_pair","_tail_count","_flat_count")))


def measure(work, pairs, aligned, order):
    data = cases(work)
    bodies = dict(images(work,aligned,order))
    objects = [work/(k+".o") for k in ("two","one","oracle","indexed","tail","flat")]
    entries = []
    for layout in ("forward","reverse"):
        exe = work/layout
        run("clang", work/"driver.o", *objects, "-o", exe)
        check(exe,bodies,data,order,aligned)
        entries.append(exe)
        objects.reverse()
    out = csv.writer(sys.stdout, lineterminator="\n")
    names = ["left","right"] if order else ["tail","flat"]
    out.writerow(["order","process","mode","two","one","zip","call","index","repeat",*names])
    rng = random.Random(491)
    for i in range(pairs):
        rng.shuffle(entries)
        for exe in entries:
            for row in csv.reader(run(exe,str(i)).splitlines()):
                out.writerow([exe.name,i,*row])


def summary(path):
    groups = {}
    rng = random.Random(493)
    with path.open() as f:
        for row in csv.DictReader(f):
            groups.setdefault((row["order"],row["mode"]),[]).append(row)
    for group, rows in sorted(groups.items()):
        result = []
        ratios_to_check = [("one",k) for k in ("two","zip","call","index","repeat")]
        if "right" in rows[0]:
            ratios_to_check = [("right",k) for k in ("left","one","zip","call","index")]
            ratios_to_check.append(("one","repeat"))
        else:
            ratios_to_check += [("tail",k) for k in ("one","zip","call","index")]
            ratios_to_check += [("flat",k) for k in ("tail","one","zip","call","index")]
        for arm,k in ratios_to_check:
            ratios = [int(r[arm])/int(r[k]) for r in rows]
            samples = sorted(median(rng.choices(ratios,k=len(rows))) for _ in range(4000))
            result.append(f"{median(ratios):.3f} [{samples[99]:.3f},{samples[3899]:.3f}]")
        print(*group, *result)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--pairs", type=int, default=0)
    parser.add_argument("--summary", type=Path)
    parser.add_argument("--align-rust",action="store_true")
    parser.add_argument("--load-order",action="store_true")
    args = parser.parse_args()
    if args.summary:
        summary(args.summary)
    else:
        with tempfile.TemporaryDirectory() as tmp:
            measure(Path(tmp), args.pairs, args.align_rust, args.load_order)
