"""@ref LLP 0049.019.003#measurement-rule — disclosed matching schedules only."""
import csv
import gzip
import hashlib
import json
import random
import statistics
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent
F = HERE.parent
OPS = {"fit": 128, "hit": 135}
ARMS = ("whole", "rain", "gale", "gold", "rustneon", "rustasm")
LAYOUTS = ("first0", "first1", "last0", "last1")


def run(*args):
    return subprocess.check_output(args, text=True)


# @ref LLP 0049.019.005#decision-experiment
def query(laser, fn, image=None, *, helpers=False):
    extra = ["--require-linked-entries", image] if image else []
    row = json.loads(run(laser, "query", "entry", F/"coral/line.lsrk",
                         HERE/(fn+("-inline.lsrm" if helpers else ".lsrm")),
                         "--symbol-prefix", "whole_", "--json", *extra))
    assert not row["proved"] and not row["selectable"]
    assert len(row["words"]) == OPS[fn] and bool(row["linked"]) == bool(image)
    return row


def build(root, laser, *, helpers=False, exchange=False):
    root.mkdir()
    cc = ["clang", "-O3", "-mcpu=native"]
    rust = ["rustc", "-O", "-C", "target-cpu=native", "-C", "panic=abort",
            "--edition=2024", "--crate-type=lib", "--emit=obj"]
    run(*cc, "-c", F/"gold/asm.S", "-o", root/"gold.o")
    for stem, source in [("rain", F/"rain/rust.rs"), ("neon", HERE/"rust/rust.rs"),
                         ("identity", HERE/"rust/identity.rs")]:
        run(*rust, source, "-o", root/(stem+".o"))
    run("llvm-objcopy", "--redefine-sym", "_gold_fit=_rustasm_fit",
        "--redefine-sym", "_gold_hit=_rustasm_hit", root/"identity.o", root/"rustasm.o")

    # Never execute a general inspection. Repackage only two named,
    # relocation-free text intervals identical to the independent control.
    words = {fn: query(laser, fn, helpers=helpers)["words"] for fn in OPS}
    text = b"".join(w.to_bytes(4, "little") for body in words.values() for w in body)
    for name in ("gold", "rustasm"):
        run("llvm-objcopy", "--dump-section", f"__TEXT,__text={root}/text",
            root/(name+".o"), root/"tmp.o")
        assert (root/"text").read_bytes() == text
    print("matched text", len(text), hashlib.sha256(text).hexdigest(), flush=True)
    with (root/"whole.s").open("x") as s:
        print(".text", file=s)
        for fn, body in words.items():
            print(f".p2align 5\n.globl _whole_{fn}\n_whole_{fn}:", file=s)
            for word in body:
                print(f".long {word}", file=s)
    run(*cc, "-c", root/"whole.s", "-o", root/"whole.o")
    with (root/"api.h").open("x") as h:
        print((F/"api.h").read_text().split("ENTRY(elm)")[0], file=h)
        for a in ARMS:
            print(f"ENTRY({a});", file=h)
        print("static const Arm arms[]={" + ",".join(f"ARM({a})" for a in ARMS) + "};", file=h)
        print("void check(void); static void live(void) {", file=h)
        for fn, body in words.items():
            print("static const U", fn, "[]={", ",".join(map(str, body)), "};", file=h)
            for a in ("whole", "gold", "rustasm"):
                print(f"assert((uintptr_t){a}_{fn}%32==0);", file=h)
                print(f"assert(!memcmp((const void*){a}_{fn},{fn},sizeof {fn}));", file=h)
        print("}", file=h)
    check = (F/"check.c").read_text().replace("j<4;", "j<6;")
    timer = (F/"time.c").read_text().replace("+(id==5?t.reps/4:0)", "")
    assert "j<6;" in check and "id==5" not in timer
    timer = timer.replace("if(argc==1)", "live(); if(argc==1)")
    for name, src in [("check", check), ("time", timer)]:
        p = root/(name+".c")
        p.write_text(src)
        run(*cc, "-c", p, "-o", root/(name+".o"))
    objects = [root/(s+".o") for s in ("whole", "neon", "rain", "gold", "rustasm")]
    if exchange:
        objects[0], objects[3] = objects[3], objects[0]
    evidence = {}
    for layout in LAYOUTS:
        exe = root/layout
        (root/"pad.s").write_text(".text\n.p2align 5\n.space " + ("32" if layout[-1]=="1" else "64"))
        run(*cc, root/"time.o", root/"check.o", root/"pad.s",
            *(objects if layout.startswith("first") else objects[::-1]), "-o", exe)
        result = [query(laser, fn, exe, helpers=helpers) for fn in OPS]
        for fn, row in zip(OPS, result):
            assert row["words"] == words[fn]
        table = {sym: addr for line in run("llvm-nm", "-gU", exe).splitlines()
                 for addr, kind, sym in [line.split()] if kind == "T" and sym.endswith(("_fit", "_hit"))}
        assert len(table) == 12 and len(set(table.values())) == 12
        evidence[layout] = dict(addresses=table, linked=[r["linked"] for r in result])
        assert run(exe).splitlines() == [a+" ok" for a in ARMS]
        print(layout, "linked and checked", flush=True)
    assert len({r["addresses"]["_whole_fit"] for r in evidence.values()}) == 4
    (root/"linked.json").write_text(json.dumps(evidence, indent=2)+"\n")
    # Additional count, layout, overflow and no-change oracles for this build.
    run(*cc, "-Dgold_fit=whole_fit", "-Dgold_hit=whole_hit", F/"gold/test.c",
        root/"whole.o", "-o", root/"verify")
    print(run(root/"verify", "check"), flush=True)


# @ref LLP 0049.019.005#endpoints-and-a-concrete-execution
def visits(root, laser):
    build(root, laser, helpers=True)
    lib = root/"spec/lib.a"
    run(laser, "build", F/"coral/line.lsrk", "--release",
        "--symbol-prefix", "spec_", "--emit-abi", lib.parent, "--static-lib", lib, "--json")
    exe = root/"visits"
    run("clang", "-std=c11", "-O3", "-mcpu=native", "-I", root, HERE/"proof/visits.c",
        *(root/(s+".o") for s in ("whole", "neon", "rain", "gold", "rustasm")), lib, "-o", exe)
    for fn in OPS:
        query(laser, fn, exe, helpers=True)
    # @ref LLP 0049.019.006#one-image — take the paired proof input
    # from the same linked executable that supplies the native calls.
    paired = run(laser, "query", "entry", F/"coral/line.lsrk", HERE/"hit-inline.lsrm",
                 "--symbol-prefix", "whole_", "--require-linked-entries", exe, "--proof-input",
                 "--with-source", "--with-labels", "--also-entry", HERE/"fit-inline.lsrm")
    (root/"Image.lean").write_text(paired)
    status = run(exe).splitlines()
    assert status == [a+" passed four fits and 36 hit queries" for a in ("spec", *ARMS)]
    print(*status, sep="\n")


def measure(root, seed=155):
    rng = random.Random(seed)
    with gzip.open(root/"paired.csv.gz", "xt") as f:
        print("session,layout,trial,seed,n,full,pass,arm,reps,ns", file=f)
        for s in range(8):
            for t in rng.sample(range(24),24):
                seed = rng.randrange(1,2**32)
                for layout in rng.sample(LAYOUTS,4):
                    lines = run(root/layout, str(t), str(seed)).splitlines()
                    assert len(lines)==72
                    for line in lines:
                        print(s, layout, t, seed, line, sep=",", file=f)
            print("session",s,flush=True)


# @ref LLP 0049.019.005#measure-placement — the same two functions
# can be linked at each other's addresses without touching any other arm.
def exchange(root, laser, *, reverse=False):
    root.mkdir()
    a, b = root/"original", root/"swapped"
    build(a, laser, helpers=True)
    build(b, laser, helpers=True, exchange=True)
    original, swapped = [json.loads((p/"linked.json").read_text()) for p in (a,b)]
    for layout in LAYOUTS:
        expected = original[layout]["addresses"].copy()
        for fn in OPS:
            k, asm = "_whole_"+fn, "_gold_"+fn
            expected[k], expected[asm] = expected[asm], expected[k]
        assert swapped[layout]["addresses"] == expected, layout
    for path in ((b,a) if reverse else (a,b)):
        print(path.name, flush=True)
        measure(path, 166)
        report(path/"paired.csv.gz")


def report(path):
    with gzip.open(path, "rt") as f:
        pairs = defaultdict(dict)
        for row in csv.DictReader(f):
            key = tuple(row[k] for k in ("session","layout","trial","seed","n","full","pass","reps"))
            assert row["arm"] not in pairs[key]
            pairs[key][row["arm"]] = int(row["ns"])
    assert len(pairs)==8*4*24*6*2
    sums = defaultdict(lambda:defaultdict(int))
    for (s,layout,_,_,n,full,_,_), times in pairs.items():
        assert set(times)==set(ARMS)
        for a, ns in times.items():
            for group in (layout,"all"):
                sums[int(n),int(full),a,group][s]+=ns
    rng = random.Random(155)
    def ratios(n,full,a,layout):
        batch = sums[n,full,"whole",layout]
        assert len(batch)==8
        return [batch[s]/sums[n,full,a,layout][s] for s in sorted(batch)]
    median = statistics.median
    for n in (17,257,4096):
        for full in (0,1):
            for arm in ARMS[1:]:
                data=ratios(n,full,arm,"all")
                band=sorted(median(rng.choices(data,k=8)) for _ in range(10000))
                layouts=[median(ratios(n,full,arm,layout)) for layout in LAYOUTS]
                print(n,("fit","both")[full],arm,
                      f"{median(data):.3f} [{band[250]:.3f}, {band[9749]:.3f}]",
                      "layouts",*(f"{x:.3f}" for x in layouts))


def refusals(root, laser):
    # Discard these file copies. Never execute a changed image.
    import tempfile
    image = root/"first0"
    data = image.read_bytes()
    for fn in OPS:
        row = query(laser,fn,image)
        offset = row["linked"]["file_offset"]
        with tempfile.TemporaryDirectory() as t:
            path = Path(t)/"copy"
            for pc,w in enumerate(row["words"]):
                changed = bytearray(data)
                start = offset+4*pc
                assert changed[start:start+4] == w.to_bytes(4,"little")
                changed[start] ^= 1
                path.write_bytes(changed)
                p = subprocess.run([laser,"query","entry",F/"coral/line.lsrk",HERE/(fn+".lsrm"),
                                    "--symbol-prefix","whole_","--require-linked-entries",path,"--json"],
                                   text=True,capture_output=True)
                assert p.returncode==1 and not p.stdout and p.stderr.strip().endswith(
                    f"linked _whole_{fn} differs at word {pc}"), (pc,p.stderr)
        print(fn, len(row["words"]), "single-word changes refused at their exact positions", flush=True)


if __name__ == "__main__":
    if not __debug__:
        sys.exit("assertions required")
    if len(sys.argv)==1:
        report(HERE/"paired.csv.gz")
    elif len(sys.argv)==4 and sys.argv[3]=="--visits":
        visits(Path(sys.argv[2]).resolve(), Path(sys.argv[1]).resolve())
    elif len(sys.argv)==4 and sys.argv[3] in ("--exchange","--exchange-reverse"):
        exchange(Path(sys.argv[2]).resolve(), Path(sys.argv[1]).resolve(),
                 reverse=sys.argv[3]=="--exchange-reverse")
    elif len(sys.argv)==4 and sys.argv[3]=="--refusals":
        refusals(Path(sys.argv[2]).resolve(), Path(sys.argv[1]).resolve())
    else:
        if len(sys.argv) != 3 and not (len(sys.argv) == 4 and sys.argv[3] == "--helpers"):
            sys.exit("expected LASER DIRECTORY [--helpers | --visits | --refusals | --exchange | --exchange-reverse]")
        out=Path(sys.argv[2]).resolve()
        build(out, Path(sys.argv[1]).resolve(), helpers=len(sys.argv)==4)
        measure(out)
        report(out/"paired.csv.gz")
