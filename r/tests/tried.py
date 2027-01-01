"""`build --tried`: what touches closed memory stops there, in Laser S and in C beside it, and says where it was closed. Usage: tried.py

Each planted mistake has to be silent in the ordinary build, or the test shows nothing. And that build has to be the C it is without the closing."""
import os, re, subprocess as sp, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
LASER, FILE = HERE.parent / "laser.py", HERE / "tried.lsr"
sys.path.append(str(HERE.parent))
from joins import NO_SLP  # noqa: E402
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
CASES = {0: ("5 7", r"^5 7$"), 1: (None, r"stopped: writes 4 bytes that are closed"), 2: ("5", rf"stopped: reads 4 bytes that are closed(?s:.*)closed by tried\.lsr:{line(chr(9) + 'poison(m.bytes[at')}, 24 bytes"),
         3: (None, r"stopped: writes 1 bytes that are closed"), 4: ("again 5", r"^again 5$"), 5: ("meant 5", r"^meant 5$"), 6: (f"{(-6 + 6) % 2 ** 32} 44 762", r"^0 44 762$")}
ROUNDS = lambda: {f"tried.lsr:{line('let a = x -%')}  5 -% 7, 1 times", f"tried.lsr:{line('return a *% 3')}  4294967294 *% 3, 3 times", f"tried.lsr:{line('if y -% a <')}  7 -% 4294967294, 2 times"}
RUNS = r"""#include <stdio.h>
#include "runs.h"
int main(void) { Pair p = {3, 5}; unsigned xs[2] = {1, 2}, n = 0; n += pick(&p, 0) + pick(&p, 1) + pick(&p, 50); n += quick(5) + quick(500) + quick(7); n += sure(xs, 2, 1); return n == 0; }
"""
# Each way to read past a guard, with lengths that fit and lengths that don't: both builds say the same
READS = """record Two: a: u32, b: u16
pub fn word(xs: u8[], n: u32) -> u64: return overread(xs[0..+n] as u64)
pub fn lane(xs: u8[], n: u32) -> u8:
	let v = overread(u8x16(xs[0..+n]))
	return v[0] +% v[15]
pub fn part(xs: u8[], n: u32) -> u32:
	let t = overread(xs[2..+n] as Two)
	return t.a +% u32(t.b)
pub fn side(xs: u8[], n: u32) -> u32: return (overread(xs[2..+n] as u32[2]))[1] if n > 3 else overread(xs[0..+4] as u32)
pub fn other(xs: u8[], n: u32) -> u32:
	let v = overread(xs[0..+n] as u32) else: return 77
	return v
"""
ASKS = r"""#include <stdio.h>
#include <sys/wait.h>
#include <unistd.h>
#include "reads.h"
#define TRY(e) do { fflush(0); int p[2]; pipe(p); pid_t c = fork(); if (!c) { dup2(p[1], 2); printf("%s = %llu\n", #e, (unsigned long long)(e)); fflush(0); _exit(0); } close(p[1]); int st; waitpid(c, &st, 0); char b[400] = {0}; if (st) read(p[0], b, 399), printf("%s: %.60s\n", #e, b); close(p[0]); } while (0)
int main(void) { unsigned char xs[32]; for (int i = 0; i < 32; i++) xs[i] = i * 7 + 65;
for (unsigned k = 0; k < 2; k++) for (unsigned n = 0, m = k ? 7 : 32; n < 18; n++) { printf("%u of %u\n", n, m); TRY(word(xs, m, n)); TRY(lane(xs, m, n)); TRY(part(xs, m, n)); TRY(side(xs, m, n)); TRY(other(xs, m, n)); } }
"""

TOUCHES = [*(f"lanes_short(xs, 64, {n})" for n in (1, 8, 15, 16)), "lanes_wide(xs, 64)", "lanes_wider(xs, 64)", "lanes_short_words(ws, 16, 3)", "lanes_store(xs, 64)", "sum(xs, 64)", "sum_fast(xs, 64)", "first_fast(xs, 64)", "count_arm(xs, 64)",
           *(f"added(xs, 64, {n})" for n in (3, 15, 40)), *(f"alike_ones(xs, 64, ys, 64, {n})" for n in (1, 4, 9, 40)), *(f"hashed(xs, 64, {n})" for n in (1, 3, 9, 20, 40)), "ranked(xs, 64, 3)", "ranked(xs, 64, 9)",
           *(f"copied(xs, 64, ys, 64, {n})" for n in (1, 4, 9, 20, 40)), "filled(xs, 64, 5)", "filled(xs, 64, 40)"]


def run(*a, **k):
    return sp.run([str(x) for x in a], stdin=sp.DEVNULL, stdout=sp.PIPE, stderr=sp.STDOUT, universal_newlines=True, timeout=100, **k)


def reads(d):
    (d / "reads.lsr").write_text(READS), (d / "asks.c").write_text(ASKS); said = []
    run(sys.executable, "-B", LASER, "build", d / "reads.lsr", "-o", d / "reads.h")
    for name, more, flags in ("one", [], []), ("two", ["--tried"], ["-fsanitize=address"]):
        p = run(sys.executable, "-B", LASER, "build", d / "reads.lsr", "-o", d / f"{name}.c", *more)
        q = run("clang", "-w", "-O1", *NO_SLP, *flags, "-I", d, "-o", d / name, d / f"{name}.c", d / "asks.c")
        if p.returncode or q.returncode: return [f"reads, {name}: {p.stdout}{q.stdout}"]
        said.append(run(d / name, env={**os.environ, "ASAN_OPTIONS": "symbolize=0:detect_leaks=0"}).stdout.split("\n"))
    return [f"overread, ordinary and tried: {a!r} and {b!r}" for a, b in zip(*said) if a != b][:3] + ["overread: nothing stops, or all does"] * (not 40 < sum("stopped" in x for x in said[0]) < 160)


def closed(d):
    """Whatever reads or writes has to be seen where `poison` has closed something: loops, lanes, short lanes, blocks in instructions, copies, comparisons, hashes."""
    main = "".join(f"case {i}: (void){c}; break;\n" for i, c in enumerate(TOUCHES))
    (d / "touch.c").write_text(f'#include <stdio.h>\n#include <stdlib.h>\n#include "closed.h"\nint main(int n, char **a) {{ uint8_t *xs = calloc(64, 1), *ys = calloc(64, 1); uint32_t *ws = calloc(16, 4); switch (atoi(a[1])) {{\n{main}}} return 0; }}\n')
    for out, more in ("closed.h", []), ("closed.c", ["--tried"]):
        p = run(sys.executable, "-B", LASER, "build", HERE / "closed.lsr", "-o", d / out, *more)
        if p.returncode: return [f"closed.lsr: {p.stdout}"]
    p = run("clang", "-w", "-O2", *NO_SLP, "-fsanitize=address", "-I", d, "-o", d / "touch", d / "closed.c", d / "touch.c")
    if p.returncode: return [f"closed.lsr: {p.stdout}"]
    env = {**os.environ, "ASAN_OPTIONS": "symbolize=0:detect_leaks=0"}
    return [f"{c} touches what is closed, and nobody says so" for i, c in enumerate(TOUCHES) if "use-after-poison" not in run(d / "touch", i, env=env).stdout]


def main():
    wrong = []
    with tempfile.TemporaryDirectory() as d:
        d = Path(d); (d / "main.c").write_text(MAIN)
        for out, more in (("tried.h", []), ("plain.c", []), ("checked.c", ["--tried"])):
            p = run(sys.executable, "-B", LASER, "build", FILE, "-o", d / out, *more)
            if p.returncode: sys.exit(f"build of {out}: {p.stdout}")
        # without the words that close, the ordinary build has to be the same C
        bare = "\n".join("" if re.match(r"\s*(un)?poison\(", l) else re.sub(r"overread\((.*)\)$", r"\1", l) if "let v =" in l else l.replace("overread(m.bytes[at + 8..+4] as u32)", "(m.bytes[at + 8..+4] as u32)").replace("tried()", "false") for l in FILE.read_text().split("\n"))
        bare = re.sub(r"^\tif at > 60000 or n > 4096: return\n$", r"\g<0>", bare); (d / "tried.lsr").write_text(bare)
        p = run(sys.executable, "-B", LASER, "build", d / "tried.lsr", "-o", d / "bare.c")
        if p.returncode: sys.exit(f"build without the words: {p.stdout}")
        if "poison" in (d / "plain.c").read_text(): wrong.append("the ordinary build closes something")
        body = lambda f: re.sub(r"tried\.lsr:\d+|/\*.*?\*/|//.*", "", (d / f).read_text())
        if body("plain.c") != body("bare.c"): wrong.append("the ordinary build isn't the C that it is without these words")
        for c, exe, flags in (("plain.c", "plain", []), ("checked.c", "tried", ["-fsanitize=address"])):
            p = run("clang", "-O2", *NO_SLP, *flags, "-I", d, "-o", d / exe, d / c, d / "main.c")
            if p.returncode: sys.exit(f"{c}: {p.stdout}")
        p = run("clang", "-O2", *NO_SLP, "-c", "-I", d, "-o", d / "x.o", d / "checked.c")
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
        if f"tried.lsr:{line('let a = x -%')}  5 -% 7" not in left(FILE, d / "7"): wrong.append("a program that is stopped leaves nothing")
        # which arms nobody took
        f = HERE / "runs.lsr"; (d / "runs.c").write_text(RUNS); (d / "all").mkdir()
        for out, more in (("runs.h", []), ("made.c", ["--tried"])): run(sys.executable, "-B", LASER, "build", f, "-o", d / out, *more)
        p = run("clang", "-O2", *NO_SLP, "-fsanitize=address", "-I", d, "-o", d / "runs", d / "made.c", d / "runs.c")
        if p.returncode: sys.exit(p.stdout)
        for _ in range(3): run(d / "runs", env={**env, "LASER_RUNS": str(d / "all")})
        if "runs.lsr" in run(sys.executable, "-B", LASER, "show", f, "--runs", d / "all", "--in", "other.lsr").stdout: wrong.append("--in isn't heard")
        said = left(f, d / "all"); parts = said.split("\n\n")
        for part, word in zip(parts[1:], ("round", "whole", "never")):
            got = {int(m[1]) for m in re.finditer(r"^  runs\.lsr:(\d+)  ", part, re.M)}; want = {i for i, l in enumerate(f.read_text().split("\n"), 1) if l.endswith(f"// {word}")}
            if got != want: wrong.append(f"{word}: lines {sorted(got)}, and it should be {sorted(want)}\n{part}")
        if not said.startswith("3 runs"): wrong.append(said[:300])
        # a hundred runs more, twenty at a time, take no more room than one, and none of them is lost
        size = lambda: sum(x.stat().st_size for x in (d / "all").iterdir()); one = size(); counts = lambda: [int(x[1]) for x in re.finditer(r"^runs\.lsr:\d+ \d+ (\d+)$", next((d / "all").glob("*.run")).read_text(), re.M)]; three = counts()
        with ThreadPoolExecutor(20) as pool: list(pool.map(lambda _: run(d / "runs", env={**env, "LASER_RUNS": str(d / "all")}), range(102)))
        if size() > one * 1.3: wrong.append(f"3 runs left {one} bytes, and 105 left {size()}")
        if not any(three) or [n * 35 for n in three] != counts(): wrong.append(f"3 runs counted {three}, and 105 counted {counts()}")
        if re.search(r"ROUND\(|WENT\(", (d / "plain.c").read_text()): wrong.append("the ordinary build counts")
        wrong += reads(d) + closed(d)
    print("\n".join(wrong) if wrong else f"tried.py: {len(CASES)} programs, and the ordinary build is unchanged"); sys.exit(bool(wrong))


main()
