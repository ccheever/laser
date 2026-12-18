"""Match each update schedule and place all hot loop heads at the same offset."""
from pathlib import Path
import csv
import random
from statistics import median
import sys

from comparison import driver, ORDERS, LINKS
from trial import HERE, base, change, run
from paired_bitmap import ratio, SIZES

ENTRIES = {"early/native/lib.a": ["early_value_different"],
           "wide/native/lib.a": ["wide_value_different"],
           "both.o": ["early_rs", "matched", "tuned"]}
ARMS = ["early", "wide", "early_rs", "matched", "tuned", "repeat"]
TRIALS = range(24)


def controls(w, entries=ENTRIES, arms=ARMS, extra=()):
    rust = (HERE/"matched.rs").read_text()
    start = rust.index("/// # Safety")
    alt = rust[start:].replace("fn matched(", "fn early_rs(")
    alt = alt[:alt.index("                x = vpadalq")]+"""                x = vpadalq_u8(x, vaddq_u8(count(p,q,0), count(p,q,32)));
                y = vpadalq_u8(y, vaddq_u8(count(p,q,16), count(p,q,48)));
"""+alt[alt.index("                p = p.add"):]
    if "four_rs" in arms:
        alt += "\n"+(HERE/"chains.rs.in").read_text()
    (w/"both.rs").write_text((HERE.parent/"rust.rs").read_text()+"\n"+rust[start:]+"\n"+alt)
    run(w, "rustc", "--edition=2024", "-Copt-level=3", "-Ctarget-cpu=native", "-Cpanic=abort",
        "--crate-type=lib", "--emit=obj", "both.rs", "-o", "both.o")
    src = driver()
    src = src[:src.index("static Pair dispatch")]+src[src.index("typedef struct { const char"):]
    src = change(src, "static const Arm arms", "extern Pair early_rs(Slice,Slice);\nstatic const Arm arms")
    calls = [symbol for names in entries.values() for symbol in names]
    calls.extend(extra)
    calls.append(calls[0])
    assert len(calls)==len(arms)
    for name in ("front_value_different","dual_value_scan","dual_value_different",
                 "four_value_scan","dual_rs","four_rs"):
        if name in calls:
            src = change(src, "static const Arm arms",
                         f"extern Pair {name}(Slice,Slice);\nstatic const Arm arms")
    rows = "".join('    {"'+a+'", '+f+', 0},\n' for a,f in zip(arms,calls))
    src = src[:src.index('    {"gold"')]+rows+src[src.index("};\nenum { N"):]
    (w/"aligned.c").write_text(src)
    run(w, "clang", "-mcpu=native", "-O3", "-Wall", "-Wextra", "-Werror",
        "-c", "aligned.c", "-o", "aligned.o")


def loop(words):
    # Identify the shortest conditional backedge enclosing a byte UADALP.
    # Record the actual address, independently of compiler loop reports.
    spans = []
    for i, word in enumerate(words):
        op = int(word,16)
        if op & 0xff000010 != 0x54000000:
            continue
        disp = (op >> 5) & 0x7ffff
        if disp < 0x40000:
            continue
        start = i+disp-0x80000
        if start >= 0 and any(int(x,16) & 0xfffffc00 == 0x6e206800 for x in words[start:i]):
            spans.append((i-start,start))
    assert spans
    return min(spans)[1]


def link(w, entries=ENTRIES):
    objects = {}
    for path, names in entries.items():
        objects.update(base.symbols(w,path,names))
    heads = {name: loop(words) for name,(_,words) in objects.items()}
    for name,(_,words) in objects.items():
        updates = sum(int(op,16) & 0xfffffc00 == 0x6e206800 for op in words)
        assert updates == (2 if name.startswith("early") else 4), (name, updates)
    print("Loop word indices", heads, flush=True)
    for order in ORDERS:
        names = list(objects)
        if order == "last":
            names.reverse()
        for i in LINKS:
            image = "aligned_"+order+str(i)
            pads = [".text", ".subsections_via_symbols"]
            layout = []
            gap = 1+4*i
            for j,name in enumerate(names):
                pad = "_space"+str(j)
                layout.extend([pad, "_"+name])
                pads += [".globl "+pad, ".no_dead_strip "+pad, pad+":", ".space "+str(4*gap)]
                if j+1 < len(names):
                    gap = (heads[name]-len(objects[name][1])-heads[names[j+1]])%16 or 16
            (w/"spaces.s").write_text("\n".join(pads)+"\n")
            (w/"placement").write_text("\n".join(layout)+"\n")
            run(w,"clang","-Wl,-order_file,placement","spaces.s","aligned.o",*entries,"-o",image)
            linked = base.symbols(w,image,objects)
            assert sorted(names, key=lambda n: linked[n][0]) == names
            addresses = []
            for n in names:
                addr, words = linked[n]
                raw = objects[n][1]
                assert words[:len(raw)] == raw
                addresses.append(addr+4*heads[n])
            print(image,run(w,w/image).strip(),*map(hex,addresses),flush=True)
            assert len({a%64 for a in addresses})==1, addresses


def measure(w, arms=ARMS, trials=TRIALS):
    rng = random.Random(133)
    with (w/"aligned.csv").open("x") as out:
        print("order,link,trial,bytes,arm,ns",file=out)
        for trial in trials:
            jobs = [(o,i) for o in ORDERS for i in LINKS]
            rng.shuffle(jobs)
            for o,i in jobs:
                rows = run(w,w/("aligned_"+o+str(i)),str(trial)).splitlines()
                assert len(rows)==len(SIZES)*len(arms)
                for row in rows:
                    print(o,i,trial,row,sep=",",file=out)


def report(path, arms=ARMS, comparisons=None, trials=TRIALS):
    cells = {}
    with path.open() as f:
        for r in csv.DictReader(f):
            key = (int(r["bytes"]),r["order"],int(r["link"]),int(r["trial"]))
            values = cells.setdefault(key,{})
            ns = float(r["ns"])
            assert r["arm"] not in values and 0 < ns < float("inf")
            values[r["arm"]] = ns
    assert len(cells)==len(SIZES)*len(ORDERS)*len(LINKS)*len(trials)
    for size in SIZES:
        for order in ORDERS:
            data = [[cells[size,order,i,t] for t in trials] for i in LINKS]
            assert all(p.keys()==set(arms) for link in data for p in link)
            for a,b in comparisons or [("early","early_rs"), ("wide","matched"), ("early","tuned"),
                        ("early","wide"), ("early","repeat")]:
                mid,lo,hi = ratio(data,a,b)
                links = [median(p[a]/p[b] for p in link) for link in data]
                print(size,order,a+"/"+b,f"{mid:.3f} [{lo:.3f}, {hi:.3f}]",
                      *(f"{x:.3f}" for x in links))


if __name__ == "__main__":
    assert __debug__
    if len(sys.argv)==1:
        report(HERE/"aligned.csv")
    else:
        root = Path(sys.argv[1]).resolve()
        controls(root)
        link(root)
        measure(root)
        report(root/"aligned.csv")
