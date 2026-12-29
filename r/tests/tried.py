"""`build --tried`: what touches closed memory stops there, in Laser S and in C beside it, and says where it was closed. Usage: tried.py

Each planted mistake has to be silent in the ordinary build, or the test shows nothing. And that build has to be the C it is without the closing."""
import os, re, subprocess as sp, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
LASER, FILE = HERE.parent / "laser.py", HERE / "tried.lsrr"
MAIN = r"""#include <stdio.h>
#include <stdlib.h>
#include "tried.h"
static Store m;
int main(int c, char **v) {
  int what = atoi(v[1]); begin(&m); unsigned a = room(&m, 24), b = room(&m, 24); write(&m, a, 5); write(&m, b, 7);
  if (what == 1) write(&m, a + 24, 1);
  if (what == 2) { give_back(&m, a, 24); printf("%u\n", read_it(&m, a)); return 0; }
  if (what == 3) m.bytes[a + 30] = 1;
  if (what == 4) { give_back(&m, a, 24); begin(&m); room(&m, 24); printf("again %u\n", read_it(&m, a)); return 0; }
  if (what == 7) { sums(5, 7); give_back(&m, a, 24); printf("%u\n", read_it(&m, a)); }
  if (what == 6) { printf("%u %u %u\n", sums(5, 7), sums(50, 7), sums(255, 1)); return 0; }
  if (what == 5) { give_back(&m, a, 24); printf("meant %u\n", looks(&m, a)); return 0; }
  printf("%u %u\n", read_it(&m, a), read_it(&m, b)); return 0;
}
"""
line = lambda text: next(i for i, l in enumerate(FILE.read_text().split("\n"), 1) if text in l)
# what the ordinary build says, and what the tried one does: a pattern that has to be there
CASES = {0: ("5 7", r"^5 7$"), 1: (None, r"stopped: writes 4 bytes that are closed"), 2: ("5", rf"stopped: reads 4 bytes that are closed(?s:.*)closed by tried\.lsrr:{line(chr(9) + 'poison(m.bytes[at')}, 24 bytes"),
         3: (None, r"stopped: writes 1 bytes that are closed"), 4: ("again 5", r"^again 5$"), 5: ("meant 5", r"^meant 5$"), 6: (f"{(-6 + 6) % 2 ** 32} 44 762", r"^0 44 762$")}
ROUNDS = lambda: {f"tried.lsrr:{line('let a = x -%')}  5 -% 7, 1 times", f"tried.lsrr:{line('return a *% 3')}  4294967294 *% 3, 3 times", f"tried.lsrr:{line('if y -% a <')}  7 -% 4294967294, 2 times"}
RUNS = r"""#include <stdio.h>
#include "runs.h"
int main(void) { Pair p = {3, 5}; unsigned xs[2] = {1, 2}, n = 0; n += pick(&p, 0) + pick(&p, 1) + pick(&p, 50); n += quick(5) + quick(500) + quick(7); n += sure(xs, 2, 1); return n == 0; }
"""


def run(*a, **k):
    return sp.run([str(x) for x in a], stdin=sp.DEVNULL, stdout=sp.PIPE, stderr=sp.STDOUT, universal_newlines=True, timeout=100, **k)


def main():
    wrong = []
    with tempfile.TemporaryDirectory() as d:
        d = Path(d); (d / "main.c").write_text(MAIN)
        for out, more in (("tried.h", []), ("plain.c", []), ("checked.c", ["--tried"])):
            p = run(sys.executable, "-B", LASER, "build", FILE, "-o", d / out, *more)
            if p.returncode: sys.exit(f"build of {out}: {p.stdout}")
        # without the words that close, the ordinary build has to be the same C
        bare = "\n".join("" if re.match(r"\s*(un)?poison\(", l) else re.sub(r"overread\((.*)\)$", r"\1", l) if "let v =" in l else l.replace("overread(m.bytes[at + 8..+4] as u32)", "(m.bytes[at + 8..+4] as u32)").replace("tried()", "false") for l in FILE.read_text().split("\n"))
        bare = re.sub(r"^\tif at > 60000 or n > 4096: return\n$", r"\g<0>", bare); (d / "tried.lsrr").write_text(bare)
        p = run(sys.executable, "-B", LASER, "build", d / "tried.lsrr", "-o", d / "bare.c")
        if p.returncode: sys.exit(f"build without the words: {p.stdout}")
        if "poison" in (d / "plain.c").read_text(): wrong.append("the ordinary build closes something")
        body = lambda f: re.sub(r"tried\.lsrr:\d+|/\*.*?\*/|//.*", "", (d / f).read_text())
        if body("plain.c") != body("bare.c"): wrong.append("the ordinary build isn't the C that it is without these words")
        for c, exe, flags in (("plain.c", "plain", []), ("checked.c", "tried", ["-fsanitize=address"])):
            p = run("clang", "-O2", *flags, "-I", d, "-o", d / exe, d / c, d / "main.c")
            if p.returncode: sys.exit(f"{c}: {p.stdout}")
        p = run("clang", "-O2", "-c", "-I", d, "-o", d / "x.o", d / "checked.c")
        if not p.returncode or "address" not in p.stdout: wrong.append("a tried build without the sanitizer isn't refused")
        env = {**os.environ, "ASAN_OPTIONS": "symbolize=0:detect_leaks=0"}
        for n, (plain, tried) in CASES.items():
            p, t = run(d / "plain", n), run(d / "tried", n, env=env)
            if p.returncode or plain is not None and p.stdout.strip() != plain: wrong.append(f"{n}, ordinary: exit {p.returncode}, {p.stdout.strip()[:200]!r}")
            if not re.search(tried, t.stdout, re.M) or ("stopped: " in tried) != (t.returncode != 0): wrong.append(f"{n}, tried: exit {t.returncode}, {t.stdout.strip()[-600:]}")
        left = lambda f, where: run(sys.executable, "-B", LASER, "show", f, "--runs", where).stdout
        for n in (6, 7): (d / str(n)).mkdir(); run(d / "tried", n, env={**env, "LASER_RUNS": str(d / str(n))})
        got = {"  ".join(l.strip().split("  ")[:2]) for l in left(FILE, d / "6").split("\n\n")[1].split("\n")[1:]}
        if got != ROUNDS(): wrong.append(f"what went round: {sorted(got)}, and it should be {sorted(ROUNDS())}")
        if f"tried.lsrr:{line('let a = x -%')}  5 -% 7" not in left(FILE, d / "7"): wrong.append("a program that is stopped leaves nothing")
        # which arms nobody took
        f = HERE / "runs.lsrr"; (d / "runs.c").write_text(RUNS); (d / "all").mkdir()
        for out, more in (("runs.h", []), ("made.c", ["--tried"])): run(sys.executable, "-B", LASER, "build", f, "-o", d / out, *more)
        p = run("clang", "-O2", "-fsanitize=address", "-I", d, "-o", d / "runs", d / "made.c", d / "runs.c")
        if p.returncode: sys.exit(p.stdout)
        for _ in range(3): run(d / "runs", env={**env, "LASER_RUNS": str(d / "all")})
        if "runs.lsrr" in run(sys.executable, "-B", LASER, "show", f, "--runs", d / "all", "--in", "other.lsrr").stdout: wrong.append("--in isn't heard")
        said = left(f, d / "all"); parts = said.split("\n\n")
        for part, word in zip(parts[1:], ("round", "whole", "never")):
            got = {int(m[1]) for m in re.finditer(r"^  runs\.lsrr:(\d+)  ", part, re.M)}; want = {i for i, l in enumerate(f.read_text().split("\n"), 1) if l.endswith(f"// {word}")}
            if got != want: wrong.append(f"{word}: lines {sorted(got)}, and it should be {sorted(want)}\n{part}")
        if not said.startswith("3 runs"): wrong.append(said[:300])
        # a hundred runs more, twenty at a time, take no more room than one, and none of them is lost
        size = lambda: sum(x.stat().st_size for x in (d / "all").iterdir()); one = size(); counts = lambda: [int(x[1]) for x in re.finditer(r"^runs\.lsrr:\d+ \d+ (\d+)$", next((d / "all").glob("*.run")).read_text(), re.M)]; three = counts()
        with ThreadPoolExecutor(20) as pool: list(pool.map(lambda _: run(d / "runs", env={**env, "LASER_RUNS": str(d / "all")}), range(102)))
        if size() > one * 1.3: wrong.append(f"3 runs left {one} bytes, and 105 left {size()}")
        if not any(three) or [n * 35 for n in three] != counts(): wrong.append(f"3 runs counted {three}, and 105 counted {counts()}")
        if re.search(r"ROUND\(|WENT\(", (d / "plain.c").read_text()): wrong.append("the ordinary build counts")
    print("\n".join(wrong) if wrong else f"tried.py: {len(CASES)} programs, and the ordinary build is unchanged"); sys.exit(bool(wrong))


main()
