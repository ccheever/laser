"""Rebuild two frozen submissions. Check both before measuring anything."""
from pathlib import Path
import hashlib
import json
import os
import random
import runpy
import shutil
import subprocess
import sys
import time

HERE = Path(__file__).resolve().parent
symbols = runpy.run_path(str(HERE.parent/"boundaries/observations/run.py"))["symbols"]
LIBYUV = "97cfb475225bdd4a73df87dc46332ba838296835c7a6ac4b9d893bbca61fb61b"
ARMS = ["blue", "gold"]
ENTRIES = {a+"/native/lib.a": [a+"_value_different"] for a in ARMS}
ENTRIES["rust.o"] = ["natural", "tuned"]
ENTRIES["yuv.o"] = ["HammingDistance_NEON", "HammingDistance_NEON_DotProd"]
ORDERS = ["first", "last"]
LINKS = range(4)
TRIALS = range(22)


def run(w, *args):
    return subprocess.check_output(args, cwd=w, text=True)


def compile_k(w, author):
    src = w/author
    shutil.copytree(HERE/author, src)
    group, callee = ("compare","count") if author == "blue" else ("tile","scan")
    names = {"blue": "compare.pair,compare.finish,compare.single",
             "gold": "tile.pair,tile.odd,tile.total"}[author]
    for mode in ("portable", "native"):
        prefix = ("portable_" if mode == "portable" else "")+author+"_"
        flags = ["--portable-blocks"]
        if mode == "native":
            flags = ["--prove-asm", "--asm-only", names, "--emit-caller", "pixels.different",
                     "--require-loop-words", "pixels.value_different="+group+".pair@43"]
        args = [os.environ["LASER"], "build", "pixels.lsrk", "--release", "--json", *flags,
                "--symbol-prefix", prefix, "--codegen-group", group+",pixels",
                "--value-result", "pixels.different,"+group+"."+callee, "--value-calls",
                "--emit-abi", mode, "--static-lib", mode+"/lib.a"]
        start = time.monotonic()
        j = json.loads(run(src,*args))
        if mode == "native":
            assert sorted(j["selected"]) == sorted(names.split(","))
            assert not j["linked_verified"] and not j["caller_verified"]
            assert j["caller_model"]["roots"][0]["name"] == "pixels.different"
            print(author, j["native"]["loop_words"])
        print(author, mode, "seconds", round(time.monotonic()-start, 2), j["archive_blake3"])


def controls(w, yuv):
    cc = ["clang", "-mcpu=native", "-O3", "-Wall", "-Wextra", "-Werror"]
    source = yuv/"source/compare_neon64.cc"
    assert hashlib.sha256(source.read_bytes()).hexdigest() == LIBYUV
    run(w, "clang++", "-mcpu=native", "-O3", "-I", yuv/"include", "-c", source, "-o", "yuv.o")
    run(w, "rustc", "--edition=2024", "-Copt-level=3", "-Ctarget-cpu=native", "-Cpanic=abort",
        "--crate-type=lib", "--emit=obj", HERE/"rust.rs", "-o", "rust.o")
    run(w, *cc, "-c", HERE/"driver.c", "-o", "driver.o")


def link(w):
    objects = {}
    for f, names in ENTRIES.items():
        objects.update(symbols(w, f, names))
    pos = {name: set() for name in objects}
    for order in ORDERS:
        for i in LINKS:
            name = order+str(i)
            names = list(objects)
            if order == "last":
                names.reverse()
            (w/"layout").write_text("".join("_"+n+"\n" for n in ["pad", *names]))
            (w/"pad.s").write_text(".text\n.globl _pad\n.no_dead_strip _pad\n_pad:\n.space %d\n" %
                                   (4*[3, 12, 21, 30][i]))
            run(w, "clang", "-c", "pad.s", "-o", "pad.o")
            run(w, "clang", "-Wl,-order_file,layout", "pad.o", "driver.o", *ENTRIES,
                *(a+"/portable/lib.a" for a in ARMS), "-o", name)
            linked = symbols(w, name, objects)
            for n, (_, words) in objects.items():
                start, actual = linked[n]
                assert actual[:len(words)] == words, (name,n,len(words),len(actual))
                pos[n].add(start)
            assert sorted(names, key=lambda n: linked[n][0]) == names, (name, linked.keys())
            print(name, run(w,w/name).strip(), *(hex(linked[n][0]) for n in objects))
    for n, values in pos.items():
        assert len(values) > 1, n
        print(n,len(objects[n][1]),"words",len(values),"addresses")


def measure(w):
    rng = random.Random(131)
    with (w/"samples.csv").open("x") as out:
        print("order,link,trial,bytes,arm,ns", file=out)
        for trial in TRIALS:
            jobs = [(o,i) for o in ORDERS for i in LINKS]
            rng.shuffle(jobs)
            for o,i in jobs:
                rows = run(w,w/(o+str(i)),str(trial)).splitlines()
                assert len(rows)==44
                for row in rows:
                    print(o,i,trial,row,sep=",",file=out)


if __name__ == "__main__":
    assert __debug__
    w = Path(sys.argv[1]).resolve()
    w.mkdir()
    for author in ARMS:
        compile_k(w,author)
    controls(w,Path(sys.argv[2]).resolve())
    link(w)
    measure(w)
