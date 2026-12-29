"""What copies cost to compile: build.py [ROUNDS]. Programs with 12 kinds of map from the library, against the same 12 written out by hand, with a second run of these as a control, and with
12 kinds of key that are equal in C against one. Processor time from a cold cache, in turn: medians of paired ratios, with 95% intervals."""
import os, random, re, shutil, statistics as st, subprocess as sp, sys, tempfile
from pathlib import Path

R = Path(__file__).resolve().parents[3] / "r"
KINDS = [(k, v) for k in ("u8", "u16", "u32", "u64", "i32", "i64") for v in ("u32", "u64")]
use = lambda i, k, v, m, key="{}", s="": f"""pub fn f{i}(xs: {k}[]) -> u64:
	var m: {m}
	for x, i in xs: m.set{s}({key.format('x')}, {v}(i))
	for x in xs:
		if x & 3 == 1: m.remove{s}({key.format('x')})
	var sum: u64 = 0
	for x in xs: sum +%= u64(m.get_or{s}({key.format('x')}, 0))
	return sum
"""


def bare(t):                                                # without copy() and take(), which a number needs none of, but the index does
    while m := re.search(r"\b(?:copy|take)\((?!edit m\.index)(?:edit )?", t):
        i, d = m.end(), 1
        while d:
            d += (t[i] == "(") - (t[i] == ")")
            i += 1
        t = t[:m.start()] + t[m.end():i - 1] + t[i:]
    return t


def by_hand():
    text, out = (R / "std/map.lsrr").read_text().split("\nfn tidy")[0], []
    for i, (k, v) in enumerate(KINDS):
        t = re.sub(r"^sum Missing.*\n", "", text, flags=re.M) if i else text
        t = re.sub(r"(?<![\w.])V(?!\w)", v, re.sub(r"(?<![\w.])K(?!\w)", k, t.replace("[K, V]", "")))
        names = sorted(re.findall(r"^(?:fn|record|const) (\w+)", t, re.M), key=len, reverse=True)
        out.append(bare(re.sub(rf"(?<!\w)(?<!entries\.)({'|'.join(names)})(?!\w)", rf"\1_{i}", t)) + "\n" + use(i, k, v, f"Map_{i}", s=f"_{i}"))
    return "\n".join(out)


library = "use map\n" + "".join(use(i, k, v, f"Map[{k}, {v}]") for i, (k, v) in enumerate(KINDS))
equal = lambda n: "use map\n" + "".join(f"record Id{i}: n: u32\n" + use(i, "u32", "u32", f"Map[Id{i}, u32]", f"Id{i}(n: {{}})") for i in range(n))
PROGRAMS = {"by hand": by_hand(), "library": library, "by hand again": by_hand(), "12 equal in C": equal(12), "one": equal(1)}
got, d = {}, Path(tempfile.mkdtemp())
for n, t in PROGRAMS.items():
    (d / f"{n}.lsrr").write_text(t)
for _ in range(int((sys.argv[1:] or [21])[0])):
    for n in random.sample(list(PROGRAMS), len(PROGRAMS)):
        cold = d / "cold"
        shutil.rmtree(cold, ignore_errors=True)
        cold.mkdir()
        a = os.times()
        sp.run([sys.executable, "-B", R / "laser.py", "build", d / f"{n}.lsrr", "-o", cold / "x.dylib"], check=True, env={**os.environ, "TMPDIR": str(cold), "LASER_CACHE": str(cold)})
        b = os.times()
        got.setdefault(n, []).append(b.children_user + b.children_system - a.children_user - a.children_system)
shutil.rmtree(d)
for n, m in ("library", "by hand"), ("by hand again", "by hand"), ("12 equal in C", "one"):
    xs = [a / b for a, b in zip(got[n], got[m])]
    draws = sorted(st.median(random.choices(xs, k=len(xs))) for _ in range(10000))
    print(f"{n:14} {st.median(got[n]):.2f} s, {m:8} {st.median(got[m]):.2f} s: {st.median(xs):.3f} [{draws[250]:.3f}, {draws[9749]:.3f}]")
