"""What functions lead to: python3 -B tests/leads.py [WORD ...]. leads.txt has programs that keep `ships no memory`, `no extern` and `only a, b`, and others that don't, and what is said then.
Each is built in several ways, because the C is put together differently in each."""
import os, platform, re, subprocess as sp, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import leads

WAYS = {"whole": ["a.dylib"], "in parts": ["a.dylib"], "for Linux": ["a.so", "--target", "x86_64-linux"]}


def one(job):
    head, text, way = job
    how = re.match(r"// (build|units|file) (.*)\n", text) or [None] * 3
    by_hand = re.search(r"^raw ", text, re.M)
    if (by_hand or how[1]) and way != "whole" or by_hand and platform.machine() != "arm64":
        return None
    with tempfile.TemporaryDirectory() as d:
        text, _, beside = text.partition(f"-- {how[2]}\n") if how[1] == "file" else (text, "", "")
        Path(d, "a.lsrr").write_text(text)
        if beside:
            Path(d, how[2]).write_text(beside)
        out, *more = how[2].split() if how[1] == "build" else ["a.o", "--target", "arm64-macos"] if by_hand else ["a.o"] if way != "for Linux" and re.search(r"^extern ", text, re.M) else WAYS[way]      # without them there is no finished lib
        word = ["build", "a.lsrr", "-o", out, *more, *["--cores"] * (" at once" in text)] if head[:5] != "says " else ["stops", "a.lsrr"]
        done = sp.run([sys.executable, "-B", HERE.parent / "laser.py", *word], cwd=d, capture_output=True, text=True, stdin=sp.DEVNULL,
                      env={**os.environ, **({"LASER_UNITS": how[2] if how[1] == "units" else "200,200,1500,0"} if way == "in parts" or how[1] == "units" else {}), "LASER_CACHE": d + "/kept"})
        said, there = done.stdout + done.stderr, Path(d, out).exists()
    last = head.rpartition(": ")[2]
    if head[:5] == "says ":
        fine = done.returncode < 2 and [x for x in said.splitlines() if re.search(r" leads? to ", x)][:1] == [last][:last != ""]
    else:
        fine = (done.returncode, said, there) == (0, "", True) if head[:4] == "yes " else (done.returncode, there) == (2, False) and re.search(rf"(ships .*, but .*|: ){re.escape(last)}", said) is not None
    return "" if fine else f"{head} ({way})\n  ended with {done.returncode}: {said}"


def along(mac):
    """Names that nobody has a word about, in a library that Clang could have made."""
    calls = ["malloc_zone_malloc", "__emutls_get_address", "__cxa_allocate_exception", "__bzero", "__udivti3", "__stack_chk_fail", "memcpy", "sqrt", "_somebody", "somebody"]
    with tempfile.TemporaryDirectory() as d:
        Path(d, "a.c").write_text("".join(f"void {n}(void);\n" for n in calls) + "void f(void) {" + "".join(f"{n}();" for n in calls) + "}\n")
        sp.run(["clang", f"--target=arm64-{'apple-macos14' if mac else 'linux-gnu'}", "-fno-builtin", "-w", "-c", "a.c", "-o", "a.o"], cwd=d, check=True)
        got = leads.brought("", Path(d, "a.o"), {"somebody": ""}, mac)
    return "" if got == ["__cxa_allocate_exception", "__emutls_get_address", "_somebody", "malloc_zone_malloc"] else f"names that Clang brings along, for {'a Mac' if mac else 'Linux'}\n  found {got}"


def main():
    asks = [x.split("\n", 1) for x in (HERE / "leads.txt").read_text().split("-------- ")[1:]]
    jobs = [(head, text, way) for way in WAYS for head, text in asks if not sys.argv[1:] or any(w in head + f" ({way})" for w in sys.argv[1:])]
    with ThreadPoolExecutor(8) as pool:
        got = [x for x in pool.map(one, jobs) if x is not None]
    got += [along(mac) for mac in (True, False)] if not sys.argv[1:] or "(whole)" in sys.argv else []
    print("\n".join([*filter(None, got), f"{got.count('')} of {len(got)} are as they should be"]))
    return got.count("") != len(got)


if __name__ == "__main__":
    sys.exit(main())
