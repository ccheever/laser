"""many.py A.lsrr B.lsrr [PROCESSES] [ROUNDS]: races two versions in S in many processes, and in each one the functions of both lie in another random order, as `laser.py time` does it.

One order says too little. The same instructions took 5% more or less for `prose` when they lay 200 bytes further on, and where names are looked up up to 10% depends on where memory lies. The interval of
a single process shows neither of them. Prints the median of the middle ratios A / B with a 95% interval, and the lowest and highest, then the same for B in another order than B."""
import collections, random, re, statistics as st, subprocess as sp, sys, tempfile
from pathlib import Path
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[2] / "r"))
import laser
R = collections.defaultdict(list)
with tempfile.TemporaryDirectory() as d:
    d = Path(d)
    (d / "t").mkdir()
    sp.run([sys.executable, "-B", HERE / "texts.py", d / "t"], check=True, stdout=sp.DEVNULL)
    sp.run(["cc", "-O2", "-o", d / "race", HERE / "race.c"], check=True)
    for k, x in enumerate(sys.argv[1:3]):
        laser.build(Path(x), d / f"{k}.c", [], False)
        laser.compile_([*laser.SHIPPED, *laser.apart((d / f"{k}.c").read_text()), "-fPIC", "-fvisibility=default", "-c", "-o", d / f"{k}.o", d / f"{k}.c"])
    names = [re.findall(r" [tT] (\S+)$", sp.run(["nm", d / f"{k}.o"], capture_output=True, text=True).stdout, re.M) for k in range(2)]
    for i in range(int((sys.argv[3:4] or [41])[0])):
        libs = []
        for n, k in ("a", 0), ("b", 1), ("again", 1):
            (d / "order").write_text("\n".join(random.sample(names[k], len(names[k]))))
            libs.append(d / f"{n}{i}.dylib")                # never the same name twice: macOS stops a process that loads a file that was written over
            sp.run(["cc", "-shared", "-o", libs[-1], d / f"{k}.o", f"-Wl,-order_file,{d / 'order'}"], check=True)
        got = collections.defaultdict(list)
        for l in sp.run([d / "race", *libs, d / "t", (sys.argv[4:5] or ["9"])[0]], capture_output=True, text=True, check=True).stdout.splitlines():
            _, w, x, y, z = l.split()
            got[w].append((int(x) / int(y), int(z) / int(y)))
        for w, xs in got.items():
            R[w].append([st.median(v) for v in zip(*xs)])
        for l in libs:
            l.unlink()
for w, xs in R.items():
    out = []
    for v in zip(*xs):
        m = sorted(st.median(random.choices(v, k=len(v))) for _ in range(5000))
        out.append(f"{st.median(v):.3f} [{m[125]:.3f}, {m[4874]:.3f}] from {min(v):.3f} to {max(v):.3f}")
    print(f"{w:10} {out[0]:50} {out[1]}")
