"""Use the existing pinned analyzer and allocation/timing harness."""
from build import once, BC, HERE, Path, run, digest, shutil, sys
import compare
import walk
import os
import platform
import subprocess

ARMS = "scheduled forced exact guard portable skip cut swap omit store original full bounded".split()


def prepare(w, root):
    libs = walk.engine(root)
    compare.fixtures(root, libs["ibex3c"], w)
    walk.CRATES = ["control"]
    walk.compile_engines(root, w, libs, broad=True)
    shutil.copy(BC / "adjacent_rust.rs", w)
    # Share the existing independent worklist without its CLI fixtures.
    worklist = (BC / "walk_checks.rs").read_text().split("fn closure(")[1]
    (w/"closure.rs").write_text("use std::collections::VecDeque;\nfn closure(" +
                                worklist.split("\n}", 1)[0] + "\n}\n")
    (w/"libs").write_text(str(libs["ibex_bc"]))


def tune(w):
    source = (w/"adjacent_rust.rs").read_text()
    source = once(source, "fn expert(", "fn incoming_only(")
    source = once(source, "                inc[i] = next;", """                dirty = (0..4).any(|j| (value[j] ^ prev[j]) & !g.uses[i][j] != 0);
                if dirty { inc[i] = next; }""")
    (w/"delta_rust.rs").write_text(source)


def compile_suite(w, memory=False):
    for f in ["suite.rs", "consumers.rs", "solvers.rs"]:
        shutil.copy(HERE / f, w)
    lib = Path((w / "libs").read_text())
    cmd = [*walk.FLAGS, "-C", "lto=fat", "-L", f"dependency={lib.parent}", "-L", ".",
           "--extern", f"ibex_bc={lib}", "--extern", "control=libcontrol.rlib",
           "--cfg", 'feature="raw_batches"']
    if (w/"libdelta.a").exists():
        tune(w)
        if "--c" in sys.argv:
            shutil.copy(HERE/"worker.c",w)
            run("clang","-std=c11","-O3","-Wall","-Wextra","-Werror","-c","worker.c",cwd=w)
            cmd.extend(["--cfg", 'feature="control_c"', "-C", "link-arg=worker.o"])
        cmd.extend(["--cfg", 'feature="followup"', "-l", "static=delta",
                    "-l", "static=delta_forced", "-l", "static=unrolled"])
    if (w/"libdelta.a").exists() or "let first=true" in (w/"scheduled/carry.lsrk").read_text():
        cmd.extend(["--cfg", 'feature="pcs"'])
    for arm in ARMS:
        cmd.extend(["-l", f"static={arm}"])
    if memory:
        cmd.extend(["--cfg", 'feature="memory"'])
    run(*cmd, "suite.rs", "-o", "memory" if memory else "bench", cwd=w)


def measure(w):
    apps = sorted(w.glob("*.ibc"))
    if len(apps) != 2:
        raise ValueError("missing apps")
    run(w/"bench", "check", *apps, cwd=w)
    with (w/"memory.txt").open("w") as f:
        run(w/"memory", "memory", *apps, cwd=w, stdout=f)
    with (w/"screen.txt").open("w") as f:
        print(platform.platform(), file=f)
        for cmd in [["sysctl", "-n", "machdep.cpu.brand_string"], ["rustc", "+1.99.1", "-vV"],
                    ["clang", "--version"]]:
            print(subprocess.check_output(cmd, text=True).strip(), file=f)
        for pattern in ["bench", "memory", "*.ibc", "lib*.a", "*.rs", "*/*.lsrk", "worker.c"]:
            for path in sorted(w.glob(pattern)):
                print(path.relative_to(w), path.stat().st_size, digest(path.read_bytes()), file=f)
        for process in range(10):
            print("load", process, *os.getloadavg(), file=f, flush=True)
            run(w/"bench", str(process), *apps, cwd=w, stdout=f)


if __name__ == "__main__":
    work = Path(sys.argv[1]).resolve()
    prepare(work, Path(sys.argv[2]).resolve())
    compile_suite(work)
    compile_suite(work, True)
    measure(work)
