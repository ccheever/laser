"""`doubt --ran`: does somebody's own test notice small mistakes? LLP 0068.038.003.

The library is built once, as it ships but with all small mistakes in it, and whoever loads it says in its environment which one is switched on: see outside.c. First the command runs without one, alone and then as many
times at once as later. Only if it always ends with 0, another end says something about a mistake. Then it runs once with each mistake that it reaches, and now and then once more without.

What a mistake does may go on for ever, take all the memory that there is, or stay behind in a session of its own. So another process starts all runs, see `Runs`, and it ends them with all that belongs to them as soon
as nobody listens to it any more. So nothing stays behind if this command is killed."""
import ctypes
import json
import os
import re
import resource
import select
import shutil
import signal
import subprocess as sp
import sys
import tempfile
import time
from collections import Counter, deque
from contextlib import suppress
from pathlib import Path

HERE = Path(__file__).resolve().parent
LONGER, SHORT = 5, 2.0                                      # a run with a mistake may take so many times as long as the slowest of the last ones without, and in any case so many seconds
LARGER, SMALL = 5, 1 << 30                                  # and each of its processes so many times the memory, and in any case so many bytes
AGAIN = 16                                                  # one in so many runs is without a mistake
MOST = 50                                                   # so many lines are listed at most, unless somebody asks for certain functions. Nobody reads more
LOOK = 0.1                                                  # so many seconds lie between two looks at all processes
STUCK = 10.0                                                # what is still there so many seconds after it was ended can't be ended


def doubt(tool, path, only, names, ran):
    # @ref LLP 0068.038.003#what-changes — a test in any language is asked what `doubt` asks laws.
    from names import AT_ONCE
    if sys.platform != "darwin":
        raise tool.Mistakes("doubt --ran ends all that the command has started, and so far it can only find that on a Mac")
    jobs, began = AT_ONCE[0], time.monotonic()
    helps = ". If they are in the way of each other, by a file or a port that all of them use, `--jobs 1` helps" * (jobs > 1)
    with tempfile.TemporaryDirectory(prefix="") as d:       # a short name, as a socket in here may have no long one
        lib, keys, lines, many = built(tool, path, only, names, Path(d))
        with Elsewhere(ran.replace("{}", str(lib)), d, many, jobs) as run:
            first, = run([0])
            if first["code"]:
                raise tool.Mistakes(f"without a small mistake the command {told(first)}, so its end says nothing about one{heard(d, first)}")
            if not first["loaded"]:
                raise tool.Mistakes("the command did not use the library {}")
            jobs = min(jobs, max(1, len(keys.keys() & {*first['reached']})))
            again = run([0] * jobs, LONGER * jobs)          # as it will be from here on
            if bad := [x for x in again if x["code"]]:
                raise tool.Mistakes(f"without a small mistake the command ended with 0, but {len(bad)} of {jobs} more runs {told(bad[0])}, so its end says nothing about one{helps}{heard(d, bad[0])}")
            each = [set(x["reached"]) for x in (first, *again)]
            reached, always = set().union(*each) & keys.keys(), set.intersection(*each)
            asked = [k for i, x in enumerate(sorted(reached), 1) for k in ([x, 0] if i % AGAIN == 0 else [x])]
            print(f"The command reaches {len(reached)} of {len(keys)} small mistakes. It took {first['seconds']:.1f} s, and to run it with each of these, {jobs} at a time, takes about "
                  f"{len(asked) * sum(x['seconds'] for x in again) / jobs ** 2:.0f} s", file=sys.stderr)
            got = run(asked, LONGER)
    plain = [x for x in got if not (x["which"] and x["reached"])]                 # as nothing was wrong in the library, its end is one more without a mistake
    if bad := [x for x in plain if x["code"] and not x["why"]]:
        raise tool.Mistakes(f"without a small mistake the command ended with 0 at first, but {len(bad)} of {len(plain)} later runs {told(bad[0])}, so its end says nothing about one{helps}")
    state = {k: "never" for k in keys}
    state.update((x["which"], x["why"] or ("noticed" if x["code"] else "not")) for x in got if x["which"] and x["reached"])
    report(keys, lines, state, only)
    if odd := reached - always:
        print(f"The command doesn't do the same each time: {len(odd)} of these are reached in some runs only. A test that draws its numbers needs the same seed each time")
    if late := sum(bool(x["why"]) for x in plain):
        print(f"Without one it went on for too long as well, {late} of {len(plain)} times, so this machine is too busy to tell")
    much = Counter(state.values())
    if reached and not much["noticed"]:
        print("With each of these the command still ends with 0, whatever the library does. Does it compare anything, and does it end with something else if that is wrong?")
    rest = [f"{much[w]} {story}" for w, story in (("not", "not noticed"), ("time", "too long"), ("memory", "too much memory"), ("never", "never reached")) if much[w]]
    print(f"{much['noticed']} of {len(state)} small mistakes are noticed{'. The others: ' * bool(rest)}{', '.join(rest)} ({time.monotonic() - began:.0f} s)")
    return 0


def told(x):
    return {"time": "went on for too long", "memory": "took too much memory"}.get(x["why"]) or f"ended with {'signal ' * (x['code'] < 0)}{abs(x['code'])}"


def heard(folder, x):
    said = Path(folder, f"{x['run']}.said").read_text(errors="replace").strip()[-2000:]
    return f". It said:\n{said}" if said else ""


def report(keys, lines, state, named):
    """Function by function what nobody noticed, and what else there is to say in few words. `named` are the functions that somebody asked about, and then all lines are listed, however many."""
    from generic import said
    many, by = Counter(x[:4] for x in keys.values()), {}
    for k, (file, line, who, what, n) in sorted(keys.items(), key=lambda x: x[1]):
        by.setdefault((file, said(who)), {}).setdefault(state[k], {}).setdefault((file, line), []).append(what + f" ({n} of {many[keys[k][:4]]})" * (many[keys[k][:4]] > 1))
    files = Counter(who for _, who in by)
    by = {who if files[who] == 1 else f"{who} in {file}": all_ for (file, who), all_ in by.items()}
    much = lambda who, *which: sum(len(x) for w, places in by[who].items() if not which or w in which for x in places.values())
    ratio = lambda who: f"{who} {much(who, 'noticed')} of {much(who)}"
    row = lambda place, whats: f"{place[0]}:{place[1]}: {lines[place]}" + f"\n    {', or '.join(dict.fromkeys(whats))}" * bool(whats)
    none = [who for who in by if much(who) == much(who, "never")]
    blind = [who for who in by if "not" in by[who] and much(who) == much(who, "not", "never") and not named]
    some = [who for who in by if "not" in by[who] and who not in blind]
    there = {place for all_ in by.values() for w, places in all_.items() if w != "never" for place in places}
    never = {place: whats if place in there else () for who in by if who not in none + blind for place, whats in by[who].get("never", {}).items()}
    if len(never) > MOST and not named:
        print(f"Nothing gets to {len(never)} lines of {', '.join(who for who in by if 'never' in by[who] and who not in none + blind)}")
    elif never:
        print("Nothing gets here:", *(row(*x) for x in sorted(never.items())), sep="\n")
    if none:
        print(f"Nothing gets to {', '.join(none)}")
    if blind:
        print(f"Nothing is noticed in {', '.join(blind)}")
    if (n := sum(len(by[who]["not"]) for who in some)) > MOST and not named:
        print(f"{n} lines have one that nobody notices. `doubt FILE {some[0]} --ran …` lists those of one function. Noticed are {', '.join(map(ratio, some))}")
    else:
        for who in some:
            print(f"{who}: {much(who, 'noticed')} of {much(who)} are noticed, and not these:", *(row(*x) for x in by[who]["not"].items()), sep="\n")
    if rest := [ratio(who) for who in by if who not in none + blind + some]:
        print(f"In the others: {', '.join(rest)}")
    for why, story in ("time", "It goes on for too long"), ("memory", "It takes too much memory"):
        if late := sorted({place for all_ in by.values() for place in all_.get(why, ())}):
            print(f"{story} with a small mistake at {', '.join(f'{file}:{line}' for file, line in late)}")


def built(tool, path, only, names, folder):
    """The library with all small mistakes in it, what those are that somebody asks about, and how many there are."""
    from generic import one_of
    from laws import library
    from names import by_cores
    g = tool.program(path)
    g.doubt = tool.named(g, names) if names else {f for f in g.files if f[:4] != "std/"}
    if by_cores(g.texts):
        from once import on_one_core
        on_one_core(g)
    text = library(g, quick=False, jumps=False)             # what does many turns at a time is made from the source, so no mistake would be in it
    tool.check(g)
    keys, lines = tool.mistakes(g)
    only, many = one_of(g, only), len(keys)
    if missing := {n for n in only if g.decls.get(n, " ")[0] not in ("fn", "pub")}:
        raise tool.Mistakes(f"there is no function {', '.join(sorted(missing))}")
    keys = {k: x for k, x in keys.items() if not only or x[2] in only}
    if not keys:
        raise tool.Mistakes(f"{path}: no small mistakes were planted, so there is nothing to notice")
    out, c, more = folder / (path.stem + (".dylib" if sys.platform == "darwin" else ".so")), folder / "library.c", folder / "outside.c"
    c.write_text(f"#define PLANTED {many}\n{text}")
    more.write_text(f'#define PLANTED {many}\n#include "{HERE}/outside.c"\n')
    tool.compile_([*tool.SHIPPED, *tool.apart(text), *tool.shared(out), "-fPIC", "-fvisibility=default", "-o", out, more, c, *tool.objects(path)])
    return out, keys, lines, many


class Elsewhere:
    """The other process, as this one sees it: it is handed runs, and tells how they ended."""

    def __init__(self, command, folder, many, jobs):
        from disk import outside
        self.count = 0
        self.it = sp.Popen([sys.executable, "-B", __file__, json.dumps([command, str(folder), many, jobs])], stdin=sp.PIPE, stdout=sp.PIPE, text=True, start_new_session=True, env=outside())

    def __call__(self, which, longer=0):
        """One run with each of these mistakes, 0 for none. One that takes so many times as long as those without is ended."""
        first, self.count = self.count, self.count + len(which)
        self.it.stdin.write("".join(json.dumps([first + i, k, longer]) + "\n" for i, k in enumerate(which)))
        self.it.stdin.flush()
        got = {}
        while len(got) < len(which):
            line = self.it.stdout.readline()
            if not line:
                raise RuntimeError("the process that starts the runs has ended before them")
            x = json.loads(line)
            got[x["run"]] = x
        return [got[k] for k in sorted(got)]

    def __enter__(self):
        for s in signal.SIGTERM, signal.SIGHUP:             # so that this one ends after all that it has started
            if signal.getsignal(s) == signal.SIG_DFL:
                signal.signal(s, lambda n, _: sys.exit(128 + n))
        return self

    def __exit__(self, *_):
        with suppress(OSError):
            self.it.stdin.close()
        self.it.wait()


# From here on it is the other process.
class Everybody:
    """All processes of a Mac. Each has a number that nobody had before, higher than those of all before it, and knows that of its parent, also when that one has ended. But if it becomes another program after that,
    launchd is its parent. So each program that a process becomes has a number, too, and a process always knows from which one it was started at first."""

    def __init__(self):
        self.c, self.text, number = ctypes.CDLL(None), ctypes.create_string_buffer(1 << 20), ctypes.c_int
        self.c.proc_listallpids.argtypes = [ctypes.c_void_p, number]
        self.c.proc_pidinfo.argtypes = [number, number, ctypes.c_uint64, ctypes.c_void_p, number]
        self.c.sysctl.argtypes = [ctypes.c_void_p, ctypes.c_uint, ctypes.c_void_p, ctypes.c_void_p, ctypes.c_void_p, ctypes.c_size_t]

    def all(self):
        pids = (ctypes.c_int * (self.c.proc_listallpids(None, 0) + 1000))()
        return {pid: who for pid in pids[:self.c.proc_listallpids(pids, ctypes.sizeof(pids))] if pid > 1 and (who := self.who(pid))}

    def who(self, pid):
        """Its number, that of its parent, that of the program it is now, and that of the program that started it."""
        got = self.about(pid, 17, 7)                        # PROC_PIDUNIQIDENTIFIERINFO
        return got and (got[2], got[3], got[4] & 0xffffffff, got[4] >> 32)

    def large(self, pid):
        got = self.about(pid, 4, 12)                        # PROC_PIDTASKINFO
        return got[1] if got else 0

    def about(self, pid, what, words):
        got = (ctypes.c_uint64 * words)()
        return got if self.c.proc_pidinfo(pid, what, 0, got, ctypes.sizeof(got)) == ctypes.sizeof(got) else None

    def notes(self, pid):
        """Which notes its environment names, if any, or None if nobody can say now. Of Apple's own programs nobody is shown that."""
        size, which = ctypes.c_size_t(len(self.text)), (ctypes.c_int * 3)(1, 49, pid)       # KERN_PROCARGS2
        if self.c.sysctl(which, 3, self.text, ctypes.byref(size), None, 0):
            return None
        said = re.search(rb"\0LASER_DOUBT=\d+ ([^\0]+)", ctypes.string_at(self.text, size.value))
        return said[1].decode() if said else ""


class Run:
    def __init__(self, n, which, longer, folder, many):
        self.n, self.which, self.longer, self.why, self.over, self.alone = n, which, longer, None, 0, 0
        self.tmp, self.notes, self.said = folder / str(n), folder / f"{n}.notes", folder / f"{n}.said"
        self.tmp.mkdir()
        self.notes.write_bytes(bytes(many + 1))


class Runs:
    """Starts runs, as many at a time as it was told, and ends them with all that they have started. Each is a session of its own. So what belongs to it is found also if it is in another group, as under `timeout`, and
    if whoever started it has ended. What has left the session, too, is found by its parent, or because LASER_DOUBT is in its environment. So one of Apple's own programs is lost if it is in another session, and its
    parent was there for less than LOOK."""

    def __init__(self, command, folder, many, jobs):
        self.command, self.folder, self.many, self.jobs, self.everybody = command, Path(folder), many, jobs, Everybody()
        self.todo, self.runs, self.whose, self.programs, self.by, self.looked, self.open, self.told = [], {}, {}, {}, {}, 0, True, b""
        self.lately, self.largest = deque(maxlen=jobs), 0   # the seconds of the last runs without a mistake, and the bytes of their largest process. So if the machine gets more to do, the others may take longer, too
        self.first = self.everybody.who(os.getpid())[0]     # nobody who was there before belongs to a run

    def go(self):
        woken, wake = os.pipe()
        os.set_blocking(woken, False), os.set_blocking(wake, False)
        signal.set_wakeup_fd(wake)                          # a run that has ended ends `select`, and so does a signal
        for s in signal.SIGCHLD, signal.SIGTERM, signal.SIGINT, signal.SIGHUP:
            signal.signal(s, lambda *_: None)
        resource.setrlimit(resource.RLIMIT_CORE, (0, resource.getrlimit(resource.RLIMIT_CORE)[1]))       # many will crash, and nobody reads what they would leave
        os.set_blocking(1, False)                           # also if nobody reads for a while, somebody has to look after the runs
        try:
            with suppress(FileNotFoundError):               # somebody has swept the folder, so whoever wanted to know is gone
                self.listen(woken)
        finally:                                            # whatever has gone wrong, nothing stays behind
            self.open = False
            while self.runs:
                self.ended()
                self.look()
                time.sleep(LOOK / 5)

    def listen(self, woken):
        text = b""
        while self.open:
            while self.todo and sum(not x.over for x in self.runs.values()) < self.jobs:
                self.start(*self.todo.pop(0))
            ready, may, _ = select.select([0, woken], [1] * bool(self.told), [], LOOK if self.runs else None)
            if woken in ready and {*os.read(woken, 1 << 16)} & {signal.SIGTERM, signal.SIGINT, signal.SIGHUP}:
                self.open = False
            if 0 in ready:
                new = os.read(0, 1 << 16)
                self.open = self.open and bool(new)         # nobody is there any more who wants to know
                *lines, text = (text + new).split(b"\n")
                self.todo += map(json.loads, lines)
            if may:
                try:
                    self.told = self.told[os.write(1, self.told):]
                except OSError:
                    self.open = False
            self.ended()
            if self.runs and time.monotonic() > self.looked + LOOK:
                self.look()

    def start(self, n, which, longer):
        x = self.by[str(self.folder / f"{n}.notes")] = Run(n, which, longer, self.folder, self.many)
        with open(os.devnull if which else x.said, "wb") as out:
            x.job = sp.Popen(["/bin/sh", "-c", self.command], stdin=sp.DEVNULL, stdout=out, stderr=sp.STDOUT, start_new_session=True, env={**os.environ, "TMPDIR": str(x.tmp), "LASER_DOUBT": f"{which} {x.notes}"})
        x.began = time.monotonic()
        self.runs[x.job.pid] = x
        if who := self.everybody.who(x.job.pid):
            self.belongs(who, x)

    def belongs(self, who, x):
        self.whose[who[0]] = x
        if x and who[2]:                                    # older systems don't number programs. There it is always 0, for everybody
            self.programs[who[2]] = x

    def ended(self):
        """Tell how those ended that have."""
        for sid, x in self.runs.items():
            if x.over:
                continue
            pid, code, used = os.wait4(sid, os.WNOHANG)
            if pid:
                x.over, x.job.returncode = time.monotonic(), -os.WTERMSIG(code) if os.WIFSIGNALED(code) else os.WEXITSTATUS(code)
                end(sid, os.killpg)                         # most of what stays behind, and the next look finds the rest
                if not self.open:
                    continue
                notes, seconds = x.notes.read_bytes(), x.over - x.began
                if not x.which and not x.why:
                    self.lately.append(seconds)
                    self.largest = max(self.largest, used.ru_maxrss)
                said = dict(run=x.n, which=x.which, code=x.job.returncode, why=x.why, seconds=seconds, loaded=bool(notes[0]), reached=[k for k in ([x.which] if x.which else range(1, self.many + 1)) if notes[k]])
                self.told += json.dumps(said).encode() + b"\n"

    def look(self):
        """Who is there, to which run do they belong, and who should be gone?"""
        now, mine = time.monotonic(), {}
        self.looked = now
        for pid, who in sorted(self.everybody.all().items(), key=lambda x: x[1]):       # parents come before their children
            me, parent, _, first = who
            if me > self.first and me not in self.whose:
                x = self.runs.get(session(pid)) or self.whose.get(parent) or self.programs.get(first)
                if not x:
                    if (notes := self.everybody.notes(pid)) is None:
                        continue
                    x = self.by.get(notes)
                self.whose[me] = x
            if x := self.whose.get(me):
                self.belongs(who, x)
                mine.setdefault(x, []).append(pid)
        for x, pids in mine.items():
            if x.longer and not x.over and not x.why:
                if max(map(self.everybody.large, pids)) > max(SMALL, LARGER * self.largest):
                    x.why = "memory"
                elif now > x.began + max(SHORT, x.longer * max(self.lately)):
                    x.why = "time"
            if x.over or x.why or not self.open:
                for pid in pids:
                    end(pid, os.kill)
        for sid, x in list(self.runs.items()):
            x.alone = x.alone + 1 if x.over and x not in mine else 0
            if x.alone > 1 or x.over and now > x.over + STUCK:      # twice, as one may start another and end while this one looks
                if x in mine:
                    print(f"nobody can end {', '.join(map(str, mine[x]))}, which the command has started", file=sys.stderr)
                shutil.rmtree(x.tmp, ignore_errors=True)
                x.notes.unlink(missing_ok=True)
                del self.runs[sid]


def session(pid):
    try:
        return os.getsid(pid)
    except OSError:
        return None


def end(pid, how):
    with suppress(ProcessLookupError, PermissionError):
        how(pid, signal.SIGKILL)


if __name__ == "__main__":
    Runs(*json.loads(sys.argv[1])).go()
