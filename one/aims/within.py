"""How much does `stops --within 10` know of what a run without a limit knows, and when does it say so? Points 2 and 4 of the test in LLP 0068.038.001.
usage: python3 -B within.py FOLDER FILE...              ten changes of one line in each program, five times one more line and five times one small mistake
       python3 -B within.py FOLDER --nothing FILE...    from nothing, after 10, 30 and 60 s
Which changes was drawn before anybody looked. One that the compiler refuses is drawn again. FOLDER gets the changed programs and the kept answers, and a run waits for nobody: look first whether the machine is quiet."""
import json, os, random, re, shutil, subprocess as sp, sys, time
from pathlib import Path
R = Path(__file__).resolve().parents[2] / "r"
MISTAKES = [(r" < ", " <= "), (r" <= ", " < "), (r" > ", " >= "), (r" >= ", " > "), (r" == ", " != "), (r" \+ 1\b", " + 2"), (r" - 1\b", " - 2"), (r" \+ ", " - "), (r" - ", " + "), (r"\b0\b", "1")]


def told(out, *args):
    """The real command. Besides what it says, this writes down how each check stands."""
    sys.path.insert(0, str(R))
    import laser, names, stands
    real = stands.counted

    def counted(x, fns):
        rows = {}
        for d in fns:
            got, cut = x.got.get(d[2]), d[2] in x.cut
            among = lambda c, cs: any(int(a) == c[0] and (not b or int(b[0]) == c[1]) for a, *b in cs)
            for c in x.marks.get(d[2], ()):
                if c[0] >> 24 not in {names.MEMORY, *stands.NEVER}:
                    known = isinstance(got, dict)
                    how = "shown" if known and not among(c, got["open"]) else "yet" if cut else "late" if not known or among(c, got.get("late", ())) else "open"
                    rows[f"{d[2]} {c[0]} {c[1]}"] = how
        Path(out).write_text(json.dumps(rows))
        return real(x, fns)
    stands.counted, sys.argv = counted, ["laser.py", *args]
    return laser.main()


def run(file, cache, *more):
    """How long that takes by the clock, and how each check stands. Nothing if the compiler refuses the program."""
    out = cache.parent / "how.json"
    out.unlink(missing_ok=True)
    t = time.time()
    done = sp.run([sys.executable, "-B", __file__, "told", str(out), "stops", str(file), *more], capture_output=True, text=True, env={**os.environ, "LASER_CACHE": str(cache)})
    return time.time() - t, json.loads(out.read_text()) if out.exists() else None, done.stderr


def inside(L):
    """The lines in functions that are no declarations and no facts."""
    fn = False
    for i, x in enumerate(L):
        fn = bool(re.match(r"(pub |inline )*fn ", x)) if x[:1].strip() else fn
        if fn and x[:1].isspace() and x.strip() and not re.match(r"\s*(//|needs|gives|keep|each|fails)\b", x):
            yield i


def changed(L, r, more):
    """This program with one more line, or with one small mistake."""
    while True:
        i = r.choice([i for i in inside(L) if not more or re.match(r"\t(let|var) \w+ = ", L[i])])
        if more:
            return i, [*L[:i], "\tlet zz_new = 1", "\tassert zz_new == 1", *L[i:]], "one more line"
        (a, b), (code, *note) = r.choice(MISTAKES), L[i].split("//", 1)
        if '"' not in code and re.search(a, code):
            return i, [*L[:i], re.sub(a, b, code, count=1) + "".join("//" + n for n in note), *L[i + 1:]], f"{a.strip()} becomes {b.strip()}"


def count(x):
    return ", ".join(f"{sum(v == w for v in x.values())} {name}" for w, name in (("shown", "shown"), ("open", "open"), ("late", "without an answer in time"), ("yet", "not known yet")))


def clone(a, b):
    shutil.rmtree(b, ignore_errors=True)
    shutil.copytree(a, b)
    return b


def ten(folder, file, many=10):
    L, r, here, k = file.read_text().split("\n"), random.Random(23), folder / file.name, 0
    shutil.copy(file, here)
    full = folder / f"{file.stem}.all"
    t, x, _ = run(here, full)
    print(f"{file.name} from nothing, no limit: {t:.1f} s, {len(x)} checks: {count(x)}", flush=True)
    while k < many:
        i, now, how = changed(L, r, k % 2 == 0)
        here.write_text("\n".join(now))
        t1, some, said = run(here, clone(full, folder / "some"), "--within", "10")
        t2, all_, _ = run(here, clone(full, folder / "no limit"))
        if not some or not all_:
            print(f"    line {i + 1}, {how}: refused. {said.strip().splitlines()[-1][:160] if said.strip() else ''}", flush=True)
            continue
        k += 1
        want = {c: v for c, v in all_.items() if v in ("shown", "open")}
        known = {c: v for c, v in some.items() if v in ("shown", "open")}
        print(f"{file.name} line {i + 1}, {how}: {t1:.1f} s, knows {len(known.keys() & want.keys())} of {len(want)} ({100 * len(known.keys() & want.keys()) / len(want):.1f} %), "
              f"{sum(want.get(c, v) != v for c, v in known.items())} of them otherwise. No limit: {t2:.1f} s, {count(all_)}. Load {os.getloadavg()[0]:.0f}", flush=True)


def nothing(folder, file):
    for limit in (10, 30, 60, None):
        shutil.rmtree(folder / "none", ignore_errors=True)
        t, x, _ = run(file, folder / "none", *(["--within", str(limit)] if limit else []))
        print(f"{file.name} from nothing, {f'--within {limit}' if limit else 'no limit'}: {t:.1f} s, {len(x)} checks: {count(x)}. Load {os.getloadavg()[0]:.0f}", flush=True)


if __name__ == "__main__":
    if sys.argv[1] == "told":
        sys.exit(told(*sys.argv[2:]))
    folder, *files = sys.argv[1:]
    Path(folder).mkdir(parents=True, exist_ok=True)
    for f in files:
        if f != "--nothing":
            (nothing if "--nothing" in files else ten)(Path(folder).resolve(), Path(f).resolve())
