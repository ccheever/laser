"""Independent second operation and matched Rust controls."""
import os
from pathlib import Path
import runpy
import shutil
import sys
from replay import BASE, ENGINE, HERE, U, build, prove

FLAGS = ["--symbol-prefix", "pop_", "--asm-only", "words.count",
         "--value-result", "read.batch,read.score,words.length", "--emit-caller", "read.batch",
         "--require-loop-words", "read.value_batch=words.count", "--unroll-loop", "read.batch=4+total"]


def link(w, prior):
    old = (ENGINE.HERE/"driver.rs").read_text()
    driver = (HERE/"pop.rs").read_text()
    driver = driver.replace("// INSERT KERNELS", old[old.index("type Row"):old.index("fn edges(")])
    driver = driver.replace("// INSERT TIMER", old[old.index("fn run("):old.index("fn batch(")])
    (w/"driver.rs").write_text(driver.replace("// INSERT MAIN", old[old.index("fn main("):]))
    shutil.copyfile(prior/"pairs.rs", w/"pairs.rs")
    libs = ENGINE.engine(Path(os.environ["IBEX3"]).resolve())
    for name, directory in (("same", HERE), ("external", ENGINE.HERE)):
        ENGINE.command(ENGINE.FLAGS+["--crate-type=lib", "--emit=obj", directory/(name+".rs"),
                                    "-o", name+".o"], w)
        shim = (w/"pop/read.rs").read_text().replace('"pop_', '"'+name+'_')
        (w/(name+".rs")).write_text(shim)
    args = ENGINE.FLAGS+["-Clto=fat", "-L", f"dependency={libs['ibex_bc'].parent}",
                          "--extern", "ibex_bc="+str(libs["ibex_bc"]),
                          "--extern", "ibex_aot="+str(libs["ibex_aot"]),
                          "--extern", "layout="+str(prior/"liblayout.rlib")]
    files = ["pop/lib.a", "same.o", "external.o"]
    for i, order in enumerate(["012", "201", "120", "102", "012"]):
        links = ["-Clink-arg="+files[int(n)] for n in order]
        extra = [] if i < 4 else ["--cfg", 'feature="memory"']
        exe = w/(f"order{i}" if i < 4 else "memory")
        ENGINE.command(args+links+extra+["driver.rs", "-o", exe], w)
        ENGINE.command([exe, "check"], w)
        print("linked", exe.name)


def inspect(w):
    symbols = runpy.run_path(str(U.parent/"observations/run.py"))["symbols"]
    expected = {}
    for arm, archive in (("pop", "pop/lib.a"), ("same", "same.o"), ("external", "external.o")):
        expected.update(symbols(w, archive, [arm+"_value_batch"]))
    copies = [symbols(w, f"order{i}", expected) for i in range(4)]
    for func, (_, words) in expected.items():
        positions = set()
        for copy in copies:
            address, linked = copy[func]
            positions.add(address)
            assert linked[:len(words)] == words, func
            if linked != words:
                assert linked[len(words):] == ["00000000"] and words[-1] == "d65f03c0"
                assert (address + len(linked)*4) % 8 == 0
        assert len(positions) > 1
        print(func, len(words), sorted(positions))


def check(w):
    m = build(w, FLAGS+["--require-linked-fold", "raw="+str(w/"order0")],
              w/"counted", w/"pop")["caller_model"]
    assert m["linked_fold"]["observation"] == "raw"


def measure(w, prior):
    inspect(w)
    apps = [prior/(app+".ibc") for app in ("mini-react-runtime","sloppy-react-dashboard")]
    (w/"memory.txt").write_text(ENGINE.command([w/"memory", "0", *apps], w))
    with (w/"pop.csv").open("x") as out:
        print("link,trial,app,case,arm,ns", file=out)
        for trial in range(48):
            for j in range(4):
                i = (trial+j) % 4
                rows = ENGINE.command([w/f"order{i}", str(trial), *apps], w).splitlines()
                assert len(rows) == 16
                for row in rows:
                    print(i, row, sep=",", file=out)


def results(w):
    BASE["v"].summary.joint.summarize(w/"pop.csv", ["app", "case"],
        "pop/same pop/external pop/inline pop/delay pop/dual pop/words pop/ship".split(), 48, 8)


if __name__ == "__main__":
    assert __debug__
    if len(sys.argv) == 1:
        results(HERE)
        sys.exit()
    root = Path(sys.argv[1]).resolve()
    w = root/"population"
    prior = root/"observations"
    w.mkdir()
    for name in ("read.lsrk","words.lsrk"):
        shutil.copyfile(ENGINE.HERE/name, w/name)
    build(w, FLAGS, w/"pop")
    link(w, prior)
    check(w)
    prove(w/"count.lean", [w/"counted/caller.lean", HERE/"Count.lean"], "checked_count")
    measure(w, prior)
    results(w)
