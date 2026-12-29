"""What S leaves on the disk: one folder below one limit, whatever is built, changed, broken off or killed. Usage: disk.py [ROUNDS] [SEED]

HOME and the temporary folder are empty at the start. Four at a time change programs and give all commands, and some are killed in the middle. Somebody looks all the time how much there is.
At the end nothing may lie anywhere but in the one folder, that has to be below its limit, and nothing of a command that was killed may be left after the next one."""
import fcntl, os, random, re, shutil, signal, subprocess as sp, sys, tempfile, threading, time
from contextlib import suppress
from pathlib import Path

HERE = Path(__file__).resolve().parent
LASER, MB = HERE.parent / "laser.py", 1                     # so small that it is full after a few rounds
PROGRAMS = ["features", "elses", "stops", "lanes", "elements", "pairs", "within", "arms", "shares", "folds"]
WAYS = [["build", "{}", "-o", "{o}.dylib"], ["build", "{}", "-o", "{o}.c"], ["build", "{}", "-o", "{o}.c", "--tried"], ["build", "{}", "-o", "{o}.o", "--parts"], ["build", "{}", "-o", "{o}.h"], ["ask", "{}", "--seconds", "0.05"],
        ["check", "{}", "--seconds", "2"], ["stops", "{}", "--seconds", "1"], ["held", "{}"], ["same", "{}", "--seconds", "1"], ["show", "{}"], ["doubt", "{}", "--seconds", "0.05"]]


def size(d):
    n = 0
    for at, _, files in os.walk(d):
        for f in files:
            try: n += os.lstat(os.path.join(at, f)).st_blocks * 512
            except OSError: pass
    return n


def full():
    """On a full disk: what is needed for a moment goes to another one if there is one. If the result has no room, it says so in a sentence, and leaves no half of it."""
    wrong = []
    with tempfile.TemporaryDirectory() as d:
        d = Path(d); disk = d / "disk"; quiet = {"stdout": sp.DEVNULL, "stderr": sp.DEVNULL}
        if sp.run(["hdiutil", "create", "-size", "20m", "-fs", "APFS", "-volname", "laserfull", d / "it.dmg"], **quiet).returncode or sp.run(["hdiutil", "attach", "-nobrowse", "-mountpoint", disk, d / "it.dmg"], **quiet).returncode:
            print("no disk image can be made here, so nobody has tried a full disk"); return []
        try:
            for n, (to, temp, want) in enumerate(((d / "a.dylib", d, 0), (disk / "b.c", d, 2), (d / "c.dylib", disk, 0))):
                for many in (1 << 16, 4096, 4096):          # to the last block, each time
                    with suppress(OSError), (disk / f"fill{n}").open("ab", 0) as f:
                        while f.write(bytes(many)) == many: pass
                done = sp.run([sys.executable, "-B", str(LASER), "build", str(HERE / "features.lsrr"), "-o", str(to)], env={**os.environ, "LASER_CACHE": str(disk / "kept"), "TMPDIR": str(temp)}, capture_output=True, text=True)
                if done.returncode != want or to.exists() == bool(want) or want and not done.stderr.strip().endswith("the disk is full, so this isn't done"): wrong.append(f"on a full disk, {to.name}: exit {done.returncode}, {'there' if to.exists() else 'not there'}, {done.stderr[-300:]}")
        finally:
            sp.run(["hdiutil", "detach", "-force", disk], **quiet)
    return wrong


def once_more(temp, cache):
    """What two attackers found on 28 December 2026, each once more."""
    wrong = []; f, env = temp / "it.lsrr", {**os.environ, "LASER_CACHE": str(cache), "TMPDIR": str(temp / "tmp"), "LASER_CACHE_MB": "1"}; (temp / "tmp").mkdir()
    go = lambda *a, **e: sp.run([sys.executable, "-B", str(LASER), *map(str, a)], env={**env, **e}, capture_output=True, text=True)
    # A program whose objects alone are more than the limit. They were thrown away while the linker was about to read them.
    many = lambda k: "".join(f"pub fn f{i}(xs: u32[]) -> u32:\n\tvar s: u32 = {i + k * (i == 7)}\n\tfor x in xs: s = (s +% x) *% {2 * i + 3} ^ (x >> {i % 31})\n\tfor x in xs:\n\t\tif x % {i + 3} == 1: s ^= x\n\treturn s\n" for i in range(1500))
    for k in range(3):
        f.write_text(many(k)); done = go("build", f, "-o", temp / "many.dylib")
        if done.returncode: wrong.append(f"build {k} of a program that is larger than the limit: exit {done.returncode} {done.stderr[-200:]}")
    # Files of somebody else in this folder stay, and a lower limit holds with the next command, whatever that is.
    (cache / "notes.txt").write_bytes(bytes(3 << 20)); os.utime(cache / "notes.txt", (1, 1)); f.write_text("pub fn half(x: u32) -> u32: return x / 2\n")
    for k in range(3): (temp / "many.lsrr").write_text(many(k)); go("build", temp / "many.lsrr", "-o", temp / "many.dylib", LASER_CACHE_MB="64")
    much = lambda: size(cache) - size(cache / "now") - (3 << 20); before = much(); go("held", f)
    if not (cache / "notes.txt").exists(): wrong.append("a file that isn't ours was deleted")
    if before < 5 << 18 or much() > 1 << 20: wrong.append(f"with a lower limit {before >> 10} KB became {much() >> 10} KB")
    # Somebody was stopped while they had the lock.
    with open(cache / "now/one", "r+") as one:
        fcntl.flock(one, fcntl.LOCK_EX)
        for k in range(2):
            start = time.time(); done = go("build", f, "-o", temp / "half.dylib")
            if done.returncode or time.time() - start > 8: wrong.append(f"while somebody has the lock, a build takes {time.time() - start:.1f} s, exit {done.returncode}")
    if left := os.listdir(temp / "tmp"): wrong.append(f"left in TMPDIR: {left}")
    # What is refused is never there, not even for a moment.
    seen, out = 0, temp / "refused.dylib"
    f.with_suffix(".c").write_text("#include <stdint.h>\nuint64_t run(void *m) { return 8; }\n"); f.write_text(REFUSED)
    job = sp.Popen([sys.executable, "-B", str(LASER), "build", str(f), "-o", str(out)], env=env, stderr=sp.PIPE, text=True)
    while job.poll() is None: seen += out.exists(); time.sleep(0.001)
    if job.returncode != 2 or seen or out.exists() or "nobody held it" not in job.stderr.read(): wrong.append(f"a library that is refused was there {seen} times, exit {job.returncode}")
    done = go("check", f, LASER_CACHE_MB="abc")
    if done.returncode != 2 or "is a number of megabytes" not in done.stderr or "Traceback" in done.stderr: wrong.append(f"LASER_CACHE_MB=abc: {done.stderr[-200:]}")
    # Four at a time put files in the place of others, larger and smaller ones. What was replaced was subtracted, also if somebody had looked meanwhile, so the counter said less than there was, for good.
    say = f"""import sys; sys.path.insert(0, {str(LASER.parent)!r}); import disk, random; r = random.Random(int(sys.argv[1])); disk.begin()
for i in range(400): disk.keep(disk.cache() / f'{{r.randrange(24):040x}}.o', bytes(r.choice([10, 5000, 60000, 250000])))"""
    for k in range(3):
        jobs = [sp.Popen([sys.executable, "-B", "-c", say, str(k * 4 + i)], env={**env, "LASER_CACHE": str(cache) + "2"}) for i in range(4)]; [j.wait() for j in jobs]
        kept, said = size(Path(str(cache) + "2")) - size(Path(str(cache) + "2/now")), int(Path(str(cache) + "2/now/one").read_text())
        if not kept <= said <= 1 << 20 or any(j.returncode for j in jobs): wrong.append(f"four who replace files: {kept} is there, the counter says {said}, and the limit is {1 << 20}")
    # A helper is killed by the one who has started it, just when it is about to count what it has kept, the first time or the second. That one goes on and ends as always, so nobody sweeps.
    say = f"""import sys; sys.path.insert(0, {str(LASER.parent)!r}); import disk, os, signal; disk.begin(); disk.keep(disk.cache() / ('a' * 40 + '.o'), b'x'); real = disk.count
for k in 1, 2:
    pid, calls = os.fork(), []
    if not pid:
        disk.count = lambda more: calls.append(more) or os.kill(os.getpid(), signal.SIGKILL) if len(calls) == k - 1 else calls.append(more) or real(more)
        disk.keep(disk.cache() / f'{{k:040x}}.o', b'x' * 9000); os._exit(0)
    os.waitpid(pid, 0)"""
    at = Path(str(cache) + "3"); sp.run([sys.executable, "-B", "-c", say], env={**env, "LASER_CACHE": str(at)}); kept, said = size(at) - size(at / "now"), (at / "now/one").read_text()
    if said and int(said) < kept: wrong.append(f"helpers were killed: {kept} is there, and the counter says {said}")
    # All that one command does is about the same text, also if somebody saves another one meanwhile.
    f.write_text("one\n"); say = f"import sys; sys.path.insert(0, {str(LASER.parent)!r}); import disk, pathlib; p = pathlib.Path({str(f)!r}); disk.begin(); a = disk.text_of(p); p.write_text('two'); print(a == disk.text_of(p) == 'one\\n')"
    if sp.run([sys.executable, "-B", "-c", say], env=env, capture_output=True, text=True).stdout != "True\n": wrong.append("a file that was saved meanwhile is read twice")
    return wrong


REFUSED = """record Cage: b: u64[64], sp: u64
extern fn run(edit m: Cage) -> u64
fn held(m: Cage) -> u64: return m.sp
fn drop(edit m: Cage, was: u64): m.sp = was
fn hold(edit m: Cage, x: u64):
	undone by drop(held)
	holds x
	m.b[m.sp % 64] = x
	m.sp += 1
pub fn both(edit m: Cage) -> u64:
	let t = run(edit m)
	let u = run(edit m)
	return t
"""


def main(rounds=400, seed=None):
    seed = random.randrange(1 << 30) if seed is None else seed; wrong, most, kinds = [], [0, 0], {"killed": 0}
    with tempfile.TemporaryDirectory() as d:
        d = Path(d); home, temp, work = d / "home", d / "temp", d / "work"; [x.mkdir() for x in (home, temp, work)]
        env = {**{k: v for k, v in os.environ.items() if not k.startswith("LASER_CACHE")}, "HOME": str(home), "TMPDIR": str(temp), "LASER_CACHE_MB": str(MB), "PYTHONDONTWRITEBYTECODE": "1"}
        mac = sys.platform == "darwin"; cache = home / ("Library/Caches/laser-s" if mac else ".cache/laser-s"); over = threading.Event()

        def look():
            while not over.is_set():
                now = size(cache / "now"); most[0], most[1] = max(most[0], size(cache) - now), max(most[1], now + size(temp)); time.sleep(0.05)

        def one(hand):
            r = random.Random(seed * 10 + hand); mine = work / str(hand); shutil.copytree(HERE, mine, ignore=lambda at, names: [n for n in names if not n.endswith(".lsrr")])
            for i in range(rounds // 4):
                f = mine / f"{r.choice([p for p in PROGRAMS if (mine / (p + '.lsrr')).exists()])}.lsrr"; t = f.read_text(); m = r.choice(list(re.finditer(r"\b\d\b", t)))
                f.write_text(t[:m.start()] + str(r.randrange(10)) + t[m.end():])           # another number somewhere: mostly a new program, and sometimes a wrong one
                way = [x.format(f, o=mine / "out") for x in r.choice(WAYS)]
                job = sp.Popen([sys.executable, "-B", str(LASER), *way], env=env, stdin=sp.DEVNULL, stdout=sp.DEVNULL, stderr=sp.DEVNULL, start_new_session=True)
                try:
                    if job.wait(r.choice([0.1, 0.2, 0.4, 0.8, 60, 60, 60, 60, 60, 60])) == 2: f.write_text(t)                 # a wrong program stays wrong, and nothing more would come of it
                    kinds[f"ended with {job.returncode}"] = kinds.get(f"ended with {job.returncode}", 0) + 1
                except sp.TimeoutExpired:
                    with suppress(ProcessLookupError, PermissionError): r.choice([os.killpg, os.kill])(job.pid, signal.SIGKILL)        # it may have ended just now
                    job.wait(); kinds["killed"] += 1      # with all that it has started, or alone

        watch = threading.Thread(target=look); watch.start()
        hands = [threading.Thread(target=one, args=(h,)) for h in range(4)]; [h.start() for h in hands]; [h.join() for h in hands]; over.set(); watch.join()
        time.sleep(1)                                                                   # what a killed one had started may still write for a moment
        sp.run([sys.executable, "-B", str(LASER), "build", str(HERE / "tried.lsrr"), "-o", str(work / "last.dylib")], env=env, stdout=sp.DEVNULL, stderr=sp.DEVNULL)
        kept, left = size(cache) - size(cache / "now"), [str(p.relative_to(d)) for p in [*temp.iterdir(), *(cache / "now").glob("laser-*")]]
        other = [str(p.relative_to(home)) for p in home.rglob("*") if p.is_file() and cache not in p.parents]
        if kept > MB << 20: wrong.append(f"{kept / 1e6:.1f} MB are kept, and the limit is {MB}")
        if most[0] > (MB << 20) * 1.5: wrong.append(f"in between it was {most[0] / 1e6:.1f} MB")
        if int((cache / "now/one").read_text() or -1) < kept: wrong.append(f"the counter says {(cache / 'now/one').read_text()}, and {kept} is there")
        if left: wrong.append(f"{len(left)} temporary things are left: {left[:5]}")
        if other: wrong.append(f"files outside of the folder: {other[:5]}")
    with tempfile.TemporaryDirectory() as d: wrong += once_more(Path(d), Path(d, "kept"))
    if sys.platform == "darwin": wrong += full()
    said = f"seed {seed}: {', '.join(f'{v} {k}' for k, v in sorted(kinds.items()))}. At most {most[0] / 1e6:.1f} MB kept and {most[1] / 1e6:.1f} MB in use for a moment"
    print("\n".join([*wrong, said])); return bool(wrong)


sys.exit(main(*map(int, sys.argv[1:])))
