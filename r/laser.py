"""Laser S: ordinary programs, and one question about them. Can this assert fail?

    python3 -B laser.py ask   FILE [LAW ...] [--old FILE] [--prove N]   look for an input that breaks a law
    python3 -B laser.py doubt FILE [FILE ...] --in NAME,NAME ...          plant small mistakes, and tell which ones no law notices
    python3 -B laser.py stops FILE [FUNCTION ...] [--in NAME,NAME]      ask the prover which checks can fail, function by function. With --inputs also what breaks them
    python3 -B laser.py safety FILE [FUNCTION ...]                   local safety without a termination claim
    python3 -B laser.py check FILE [LAW or FUNCTION ...]                both at once, for laws too: what is proved, and what to repair first
    python3 -B laser.py same  FILE [FUNCTION ...]                       show that a `fast` body always does what the plain one does
    python3 -B laser.py run   FILE                                      run its `main`
    python3 -B laser.py build FILE -o OUT                               OUT.c is plain C, OUT.dylib or OUT.so a library, and OUT.h or OUT.rs what C, C++ or Rust need to call it
    python3 -B laser.py effects FILE [NAME ...]                        inspect lowered calls through concrete functions
    python3 -B laser.py show  FILE [NAME ...]                           the machine code of that library, beside its lines of R
    python3 -B laser.py from-c FILE.h -o NAME.lsr NAME ...             constants for S that C works out, and a check that they stay the same
    python3 -B laser.py where FILE [--ran COMMAND]                      run its `main`, and tell which lines take the time, copy and ask for memory

`--prove N` also hands the same C to the CBMC that comes with Kani, for arrays of up to N elements.

Two laws need no author. With --old, every changed function answers as it did. A `pub` function stops for no input."""
import argparse
import ctypes
import errno
import gc
import hashlib
import marshal
import os
import random
import re
import shutil
import signal
import subprocess as sp
import sys
import tempfile
import traceback
import time
from array import array
from concurrent.futures import ThreadPoolExecutor
from contextlib import ExitStack, suppress
from functools import cache
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import generic
from beside import INSIDE, Beside
from bounded import prove
from clock import UNTIL
from disk import NotText, begin, cache as kept_in, keep, move, outside, text_of, was_kept
from generic import STD, adopt, all_named, called_by, one_of, ours, said
from joins import ASKS, FRAME, FRAMES, LIBM, NO_SLP, PROBED, WATCHED, linked, settled, too_large
from laws import ROOM, all_of, law, library, look_at_all, never_stops, source, tables, whole
from names import ANEW, AT_ONCE, CORES, KINDS, LONG, MADE, MANY, NOTES, TRIED, by_cores, its_c, line_in, written_here
from program import BY_NAME, TAKEN as OF_C, Program, waits, word
from show import BYTES, counted, show
from telling import exact, far_from_c, missing as not_found, stood_in
from units import TooMuch, compiled, one, units
from syntax import Wrong

CBMC = next(iter(sorted(Path.home().glob(".kani/kani-*/bin/cbmc"))[::-1]), None)
CLANG = ["clang", "-fno-strict-aliasing", "-ffp-contract=off", *NO_SLP, *FRAMES, *([] if ASKS else PROBED), "-I", str(HERE)]
SHIPPED = ["-O3", "-fno-stack-protector"]                  # every access is checked, so nothing can write over the stack
LAST = ["-fno-strict-aliasing", "-fno-fast-math", "-ffp-contract=off"]      # what the numbers need stands behind what somebody asks for
SHIP = lambda flags: [*SHIPPED, *flags, *LAST]               # of several that say the same thing Clang takes the last one, so another `-O` counts. Who says where a header lies doesn't ask for a slow library
LINES = ["-gline-tables-only"]                              # for `show` and `where`. With names too, Clang keeps a note for each variable of each copy of a function: 16 that call the one before twice took for ever
STACK = ["-Wl,-stack_size,0x10000000"] if sys.platform == "darwin" else []


TOLD = set()                                                # which programs were told that `at once` runs on one core


class Mistakes(Exception):
    pass


def only_in(path, names):
    """The files that `--in` names, `sort` or `sort.lsr`. With one that isn't there nobody would be asked about anything, and that could look like an answer."""
    names = [Path(n).stem for n in names.split(",") if n]
    if names and (missing := sorted(set(names) - {Path(f).stem for f in program(path).files})):
        raise Mistakes(f"--in {', '.join(missing)}: {path.name} doesn't use such a file")
    return names


def own_too(name):
    return f"what S makes has a {name} of its own, so this one needs another name. A function in C can have one and call it"


def apart(text):
    """Clang would move what is alike in the arms of a loop into a function of its own."""
    return ["-mno-outline"] if "goto *" in text else []


def check(g):
    """Everything that is wrong with a program, at once."""
    for n in g.externs:                                     # after `static` C takes ours for it, and nobody hears of it
        if any(re.search(rf"\bstatic\b[^;{{}}()=]*\b{n}\s*[(\[]", x) for x in g.helpers.values()):
            g.errors.append(Wrong(g.decls[n][1], own_too(n)))
    told = sorted({(e.at, e.what) for e in g.errors + (g.old.errors if g.old else [])})
    if told:
        raise Mistakes(said("\n".join(f"{g.where(at)}: {what}" for at, what in told)))


def program(path, old=None):
    g = Program(path)
    if old:
        g.old = Program(old, new=g)
        if g.plan.moved != g.old.plan.moved:                # a name that is there twice in one of them is called the same in the other
            both = g.plan.moved | g.old.plan.moved
            g = Program(path, moved=both)
            g.old = Program(old, new=g, moved=both)
    check(g)
    return g


def ready(path, believe=None, without=(), checked=None):
    """The program as it ships. `same` was wrong too often to decide that alone, so a fast body takes the place of the plain one
    only if whoever builds it says --believe-same, and `same` believes it too."""
    g = checked or program(path)
    if not CORES[0] and by_cores(g.texts):
        from once import on_one_core
        look = Program(path)                                # whether these turns may run at once is still asked, but of another copy
        look.hands = True
        for d in look.fns("fn", "pub"):                     # who calls it from outside, and with what, is looked at in the program that ships
            look.function(d)
        check(look)
        if (n := on_one_core(g)) and path not in TOLD:
            TOLD.add(path)
            which = "`at once` or `tasks:`" if any("tasks:" in x for x in g.texts) else "`at once`"
            print(f"{path.name}: {which} runs on one core in {n} place{'s' * (n > 1)}. With --cores it uses all of them: see guide/threads.md", file=sys.stderr)
    if g.fast and not (BELIEVE if believe is None else believe):
        print(f"{path.name}: plain bodies ship for {said(', '.join(g.fast))}. With --believe-same the fast ones do, where `same` finds no difference", file=sys.stderr)
    elif g.fast:
        from same import answers
        for n, why in answers(g, list(g.fast)).items():
            if why is None:
                g.ships.add(n)
            else:
                print(f"{g.where(g.fast[n][1])} {said(n)}: the plain body ships, because the fast one is not shown to do the same: {why}", file=sys.stderr)
    for n in without:                                       # see `other`
        del g.asm[n]
    for n in g.asm:                                         # instructions, and the blocks do what they leave over
        for at, why in instructions(g, n):
            print(f"{g.where(at)} {said(n)}: {why}", file=sys.stderr)
    for n, blocks in g.turned.items():
        if g.decls.get(n, " ")[0] not in ("fn", "pub"):
            raise Mistakes(f"{g.where(blocks[0][1])}: there is no function {n} that this could be a block for{none_for(g, n)}")
        from judge import proved
        why = n not in g.shown and proved(g, n, blocks)
        if why:
            print(f"{g.where(blocks[0][1])} {said(n)}: the plain loop ships, without blocks: {said(why)}", file=sys.stderr)
    return g


def none_for(g, name):
    return ". It is for many types, and a block is proved for one" * (g.decls.get(name, " ")[0] == "anyfn")


def instructions(g, name):
    import asm
    import judge
    if g.decls.get(name, " ")[0] not in ("fn", "pub"):
        raise Mistakes(f"{g.where(g.asm[name][0][1])}: there is no function {name} that this could be a block for{none_for(g, name)}")
    got, said = asm.judged(g, name, [(b[3], b[4]) for b in g.turned.get(name, [])], judge.ask)
    if got:
        g.shown[name] = got
    written = {at: {n: w for w, n in asm.own(g, at).items()} for at, _ in said}
    return [(at, re.sub(r"\w+", lambda m: written[at].get(m[0], m[0]), why)) for at, why in said]


def other(g, out):
    """The loops whose instructions in this library are not those that were judged, word for word. They have to ship without."""
    if not g or not g.code:
        return ()
    from asm import missing
    bad = missing(g.code, out)
    for n in bad:
        print(f"{g.where(g.asm[n][0][1])} {n}: this ships without its instructions: nothing calls it, or what the assembler made of them is not what was judged", file=sys.stderr)
    return bad


FAR = 32 << 10                                              # so far from the start of a record Arm64 finds a word with one instruction


STYLE = "\n".join(["#ifdef __clang__                                       // what a program has written needs no advice on style", *(f'#pragma clang diagnostic ignored "-W{x}"' for x in
                    ("parentheses", "unused", "unused-parameter", "unneeded-internal-declaration", "switch-bool", "address-of-packed-member")), "#endif", ""])


def behind(g):
    """Records with small fields behind a large array: each use of these takes more instructions, and nobody would think of that."""
    for d in g.fns("struct"):
        at, far, small = 0, None, []
        for n, t in g.fields(("struct", d[2])) if d[2] in g.parts and d[2] not in g.devices else ():
            if at >= FAR and far and not isinstance(t, tuple):
                small.append(n)
            much = g.size(t)
            if not much:
                break
            at, far = at + much, n if much >= FAR else far
        if small:
            yield f"{g.where(d[1])}: in {said(d[2])}, {' and '.join([', '.join(small[:3]), *[f'{len(small) - 3} more'] * (len(small) > 3)])} stand behind {far}, which is large, so each use of them takes more instructions. Put what is large last"


def promised(g, text, out, versions=1, look=None, how=None):
    """Look at the machine code in the finished library for what functions promise of it. If that isn't so, there is no library."""
    for line in (*behind(g), *far_from_c(g)):
        print(line, file=sys.stderr)
    from promised import broken, heads
    if out.suffix == ".c" and (many := len(heads(g, text))):
        print(f"{g.path.name}: {many} function{'s promise' if many > 1 else ' promises'} something of {'their' if many > 1 else 'its'} machine code, and in C nobody has looked if that holds. In a `.o` or `.dylib` it is looked at", file=sys.stderr)
    from leads import broken as leads
    try:
        if bad := [*leads(sys.modules[__name__], g, text, how, out), *broken(g, text, look or out, versions, objects(g.path))]:
            raise Mistakes("\n".join(bad))
    except BaseException:
        out.unlink(missing_ok=True)
        raise


def alike(path, only, seconds):
    g = program(path)
    asked, only = only, [m for n in only for m in [m for m in g.plan.all_called(n) if m in g.fast] or [n]]
    missing = {n for n in asked if n in only and n not in g.fast}
    if missing or not g.fast:
        raise Mistakes(f"there is no fast body for {', '.join(sorted(missing))}" if missing else "there is no fast body here")
    from same import answers
    start, got = time.perf_counter(), answers(g, only or list(g.fast), seconds)
    for n, why in got.items():
        print(f"{g.where(g.fast[n][1])} {said(n)}: {'no difference found by the proof, so it ships with --believe-same' if why is None else f'not shown, so the plain body ships: {why}'}")
    print(f"{sum(x is None for x in got.values())} of {len(got)} fast bodies look the same ({time.perf_counter() - start:.1f} s)")
    return any(x is not None for x in got.values())


def objects(path):
    """Files in C or assembly next to a program that hold its `extern` functions."""
    text, seen, out = [path], set(), []
    while text:
        p = text.pop()
        if p in seen or not p.exists():
            continue
        seen.add(p)
        t = text_of(p)
        text += [p.parent / (n + p.suffix) for n in re.findall(r"^use[ \t]+(\w+)", t, re.M)]
        if re.search(r"^extern[ \t]+fn", t, re.M) and (c := its_c(p)):
            out.append(c)
            if own := bodies(c, c.stat().st_mtime_ns) & OF_C:       # whoever calls them: this C, another file of the program, or what S makes
                raise Mistakes("\n".join(f"{c.name}: {BY_NAME.format(n)}" for n in sorted(own)))
    return out


@cache
def bodies(c, _):
    """The functions that a file in C writes for everybody, and not as `static`. If Clang can't read it alone, because something in `--flags` belongs to it, what looks like one counts."""
    done = sp.run(["clang", "-S", "-emit-llvm", "-O0", "-w", "-I", str(HERE), "-o", "-", str(c)], capture_output=True, text=True, errors="replace")
    return {*(re.findall(r"(?m)^(?!static\b|\s)[^\n;{}()]*?(\w+)\s*\([^;{}]*\)\s*\{", text_of(c)) if done.returncode else re.findall(r'^define (?!internal |available_externally )[^@\n]*@"?(?:\\01_?)?(\w+)', done.stdout, re.M))}


def compiling(args, how=(WATCHED,)):
    args = [*map(str, args)]
    return sp.Popen([*CLANG, *args, *how, *([] if {"-c", "-S", "-fsyntax-only"} & {*args} else LIBM)], stderr=sp.PIPE, text=True, start_new_session=not INSIDE[0])


def ended(job, args):
    """Whether this was compiled, and what Clang said. If that isn't good yet, it is compiled again: see joins.py."""
    def done(job):
        said = job.communicate()[1]
        return job.returncode, said
    code, said = settled(*done(job), lambda how: done(compiling(args, how)), args[args.index("-o") + 1] if "-o" in args else None)
    return not code, said


def compile_(args):
    fine, said = ended(compiling(args), args)
    if not fine:
        raise Mistakes(disliked(said))


ITS_OWN = "what S makes for this program has a {0} of its own, so `pub fn {0}` needs another name"


def disliked(said):
    if large := too_large(said, FRAME, "no function may keep more than"):
        return large
    taken = re.search(r"symbol '_?(\w+)' is already defined|duplicate symbol '_?(\w+)'|duplicate symbol: (\w+)", said)
    if taken:
        name = next(filter(None, taken.groups()))
        return ITS_OWN.format(name)
    taken = re.search(r"error: (?:conflicting types for|redefinition of|static declaration of|non-static declaration of) '(\w+)'", said)
    if taken and MADE.fullmatch(taken[1]):
        return ITS_OWN.format(taken[1])
    if taken:
        return f"the headers of the system have another {taken[1]}, so this one needs another name. A function in C can have one and call it"
    if names := sorted(not_found(said)):
        return f"nobody has {' and '.join([', '.join(names[:-1])] * (len(names) > 1) + names[-1:])}. What is `extern` is written in C, in the file of the same name with `.c`"
    if "No space left on device" in said:
        raise OSError(errno.ENOSPC, "")
    return "the C compiler does not like what Laser S wrote:\n" + "\n".join(sorted((x for x in said.splitlines() if "error" in x or "Undefined" in x or "_" in x), key=lambda x: "error" not in x))[:1500]


# Most mistakes break a law within a few hundred runs. A build that is slow but soon there finds those, while the better
# one is still being made. This is how long it looks, in seconds.
QUICK = 0.2
BELIEVE = False                                             # --believe-same


def search(exe, laws, seconds, seed, blocks):
    said, reached = [], set()
    with ThreadPoolExecutor(AT_ONCE[0]) as pool:
        jobs = list(pool.map(lambda x: sp.run([exe, str(seconds), str(seed), x[0]], stdout=sp.PIPE, text=True, errors="replace", env={"BLOCKS": "1"} if blocks else {}), laws))
    for j in jobs:
        text, *hit = j.stdout.split("\1")
        said.append(generic.said(text))
        reached |= {int(x) for x in hit}
    return jobs, said, reached


def asked(path, only):
    """The program and these laws, without what they don't call. Nothing if that takes the ordinary way."""
    from kept import NotKept, kept_laws
    try:
        return kept_laws(path, only, law, never_stops)
    except (NotKept, TooMuch, Wrong):
        return None


def ask(path, only=(), old=None, seconds=1.0, seed=0, most=0, blocks=False, keep=None):
    start = time.perf_counter()
    if most and not CBMC:
        raise Mistakes("--prove takes the prover that comes with Kani: cargo install kani-verifier")
    g, laws = only and not old and not blocks and asked(path, only) or (program(path, old), None)
    laws = laws or whole(g, all_named(g, only))
    check(g)
    there = {n for n, _, _ in laws} | {n + "_as_before" for law, _, _ in laws if law.endswith("_as_before") for n in called_by(g, law[:-len("_as_before")])}
    missing = {n for n in only if not there & {n, *all_named(g, [n])}}
    skipped = said("\n".join(f"{', '.join(names)}: not compared, because {why}" for names, why in ((g.skipped, "what goes in or comes out has changed"), (g.fresh, "the version before has none")) if names))
    if missing or not laws:
        raise Mistakes(f"there is no law {', '.join(sorted(missing))}" if missing and not skipped else skipped or "there is no law here")
    with tempfile.TemporaryDirectory() as d:
        c, exe = Path(d, "ask.c"), str(Path(d, "ask"))
        c.write_text(source(g, laws))
        check(g)
        if keep:
            keep.write_text(c.read_text())
        read = time.perf_counter()

        def done(job, how):
            """Once more with a body for each function of C that isn't here."""
            fine, said = ended(job, how)
            if not fine:
                text = stood_in(g, c.read_text(), said)
                if not text:
                    raise Mistakes(disliked(said))
                c.write_text(text)
                compile_(how)
        fast, soon = (["-O1", "-o", exe, c, *objects(path), *STACK], ["-O0", "-o", exe + "0", c, *objects(path), *STACK])
        better = compiling(fast)
        try:
            jobs = []
            if seconds > QUICK:
                done(compiling(soon), soon)
                first = time.perf_counter()
                jobs, texts, reached = search(exe + "0", laws, QUICK, seed, blocks)
            if any(j.returncode for j in jobs):
                exe += "0"
            else:
                done(better, fast)
                first = first if jobs else time.perf_counter()
                jobs, texts, reached = search(exe, laws, seconds, seed, blocks)
        finally:
            if better.returncode is None:                   # nobody needs it any more, and what it has started writes files too
                with suppress(OSError):
                    os.killpg(better.pid, signal.SIGKILL)
                better.wait()
        print(exact(g, "".join(texts)), end="")
        bad = max(1 if j.returncode else 0 for j in jobs)
        for j, (n, _, _) in zip(jobs, laws):
            if j.returncode < 0:
                print(f"{n}: the program itself died, signal {-j.returncode}")
        if skipped:
            print(skipped)
        if blocks:
            mine = [(i, at) for i, at in enumerate(g.spots) if not ours(g, at) or STD in path.resolve().parents]
            never = [g.where(at) for i, at in mine if i not in reached]
            print(f"{len(mine) - len(never)} of {len(mine)} blocks reached. Never: {' '.join(never) or 'none'}")
        print(f"  read {1000 * (read - start):.0f} ms, first runs after {1000 * (first - start):.0f} ms, all {1000 * (time.perf_counter() - start):.0f} ms", file=sys.stderr)
        if most:
            with ThreadPoolExecutor(min(8, AT_ONCE[0])) as pool:
                for text, broken in pool.map(lambda x: prove(CBMC, g, x, c, exe, most), laws):
                    print(said(text), end="")
                    bad = bad or int(broken)
    return bad


def doubt(paths, only, names, seconds, seed):
    """Laws that never break may be true, or may not look. So make one small mistake after another in these files.
    It counts as noticed if any law in any of the files with laws breaks, so each one tries what is left."""
    if not 0 < seconds < float("inf"):
        raise Mistakes("doubt --seconds must be finite and positive")
    state, lines, unavailable = {}, {}, set()               # (0: no replay, 1: surviving, 2: noticed), unsupported, unreplayable, limits
    for path in paths:
        g = program(path)
        g.doubt = {f for f in g.files if f.removeprefix("std/") in {n + path.suffix for n in names} or f in names}
        if not g.doubt:
            raise Mistakes(f"say `--in` which files to doubt: {', '.join(sorted(set(g.files)))}")
        laws = whole(g, all_named(g, only))
        check(g)
        if missing := {n for n in only if not {n for n, _, _ in laws} & set(all_named(g, [n]))}:
            raise Mistakes(f"there is no law {', '.join(sorted(missing))} in {path}")
        with tempfile.TemporaryDirectory() as d:
            c, exe, n = Path(d, "doubt.c"), str(Path(d, "doubt")), min(8, AT_ONCE[0])
            c.write_text(source(g, laws))
            check(g)
            many, keys = {}, {}
            for k, (at, what, who) in enumerate(g.planted, 1):      # each specialization and repeated operation retains its own identity
                many[at, what, who] = many.get((at, what, who), 0) + 1
                keys[k] = g.files[at >> 16], line_in(g, at), str(who), what, many[at, what, who]
                lines[keys[k][:2]] = g.texts[at >> 16].split("\n")[keys[k][1] - 1].strip()
            if not keys:
                raise Mistakes(f"{path}: no small mistakes were planted; no mutation trials ran")
            left = [str(k) for k, key in keys.items() if state.get(key, (0, 0, 0, 0))[0] != 2]
            how = ["-O1", "-o", exe, c, *objects(path), *STACK]
            fine, errors = ended(compiling(how), how)
            if not fine:
                text = stood_in(g, c.read_text(), errors)
                if not text:
                    raise Mistakes(f"{path}: doubt could not compile; no mutation results\n{disliked(errors)}")
                # @ref LLP 0068.036.001#research-and-revised-design — missing C is a trap, never a fabricated answer.
                table = re.search(r"\bkinds\[\] = \{(.*?)\}", c.read_text(), re.S)
                kind = len(re.findall(r'"[^"]*"', table[1])) - ("nobody has it here" in table[1])
                unavailable.update(not_found(errors))
                c.write_text(f"#define UNAVAILABLE_KIND {kind}\n" + text)
                compile_(how)
            # Native stdout belongs to user C too; only the inherited result channel can report mutations.
            with ExitStack() as opened:
                assigned = [left[i::n] for i in range(n) if left[i::n]] or [[]]
                channels = [opened.enter_context(tempfile.TemporaryFile(mode="w+", encoding="utf-8", errors="replace")) for _ in assigned]
                tokens = [os.urandom(16).hex() for _ in assigned]
                jobs, said = [], []
                # A native call may never return to Laser's step counter. One deadline covers all owned workers.
                budget = min(300.0, max(5.0, 5 + 8 * seconds * max(1, len(laws)) * (1 + max(map(len, assigned)) / 2)))
                deadline = time.monotonic() + budget
                try:
                    for ids, channel, token in zip(assigned, channels, tokens):
                        jobs.append(sp.Popen([exe, str(seconds), str(seed), *ids], stdout=sp.PIPE, text=True, errors="replace", start_new_session=True,
                                             pass_fds=(channel.fileno(),), env={**os.environ, "LASER_DOUBT_REPORT_FD": str(channel.fileno()), "LASER_DOUBT_TOKEN": token}))
                    for job in jobs:
                        text = job.communicate(timeout=max(0.001, deadline - time.monotonic()))[0]
                        said.append(text)
                        if job.returncode:
                            why = f"signal {-job.returncode}" if job.returncode < 0 else f"exit {job.returncode}"
                            raise Mistakes(f"{path}: doubt execution failed ({why}); no mutation results\n{text.strip()}")
                except sp.TimeoutExpired:
                    raise Mistakes(f"{path}: doubt incomplete: native worker watchdog ({budget:.1f} s); no mutation results") from None
                finally:
                    for job in jobs:
                        if job.poll() is None:
                            with suppress(ProcessLookupError):
                                job.kill()
                    for job in jobs:
                        try:
                            job.communicate(timeout=1)
                        except sp.TimeoutExpired:
                            job.stdout.close()
                            with suppress(sp.TimeoutExpired):
                                job.wait(timeout=1)
                for channel in channels:
                    channel.seek(0)
                reports = [channel.read() for channel in channels]
        result, baseline = {}, []
        try:
            for text, ids, token, output in zip(reports, assigned, tokens, said):
                rows = text.splitlines()
                if len(rows) == 1 and rows[0].startswith("BASELINE "):
                    marker, i, why, deep, completed = rows[0].split()
                    i, why, deep = int(i), int(why), int(deep)
                    if completed != token or not 0 <= i < len(laws) or deep not in (0, 1) or not 0 < why >> 24 <= len(KINDS):
                        raise ValueError()
                    baseline.append((i, why, deep, output))
                    continue
                if not rows or rows.pop() != f"DONE {token}":
                    raise ValueError()
                pending, worker = set(map(int, ids)), {}
                for row in rows:
                    k, v, unsupported, unreplayable, limits = map(int, row.split())
                    if k not in pending or k in worker or v not in (0, 1, 2) or unsupported not in (0, 1) or unreplayable not in (0, 1) or not 0 <= limits <= 7:
                        raise ValueError()
                    worker[k] = v, unsupported, unreplayable, limits
                if set(worker) != pending:
                    raise ValueError()
                result.update(worker)
        except (ValueError, KeyError):
            raise Mistakes(f"{path}: doubt returned incomplete or invalid mutation results") from None
        if baseline:
            i, why, deep, output = baseline[0]
            kind, at = why >> 24, why & 0xffffff
            reason = ("goes more than 16,384 calls deep" if deep else "has not ended after 67 million steps") if kind == LONG else KINDS[kind] if kind < len(KINDS) else "this is a function of C, and nobody has it here"
            place = f", {g.where(at)}" if at else ""
            incomplete = "\nIncomplete: the original exceeded a runner limit; no mutation results." if kind in (LONG, MANY) else ""
            if incomplete and laws[i][0] not in g.decls:
                incomplete += f" Nobody wrote this law, as there is one for each `pub fn`. If that is meant to go on for ever, name the laws that count: `doubt {path.name} LAW`"
            raise Mistakes(f"{path}: nothing was planted yet, and {generic.said(laws[i][0])}: {reason}{place}{incomplete}\nNative output:\n{output.strip()}")
        for k, values in result.items():
            old = state.get(keys[k], (0, 0, 0, 0))
            state[keys[k]] = (max(old[0], values[0]), *(a | b for a, b in zip(old[1:], values[1:])))
    for found_, story in ((lambda v: v == (0, 0, 0, 0), "Nothing gets here:"),
                          (lambda v: v[0] == 1 and not any(v[1:]), "No law notices:"),
                          (lambda v: v[1], "Unsupported foreign call with this mistake:"),
                          (lambda v: v[2], "Discovery could not be replayed:"),
                          (lambda v: v[3] & 1, "Incomplete mutation trial: choice-tape limit:"),
                          (lambda v: v[3] & 2, "Incomplete mutation trial: step limit:"),
                          (lambda v: v[3] & 4, "Incomplete mutation trial: call-depth limit:")):
        found = {}
        for (file, line, who, what, occurrence), values in sorted(state.items()):
            if found_(values):
                found.setdefault((file, line), {}).setdefault(what, []).append((who, occurrence))
        if found:
            print(story)
            for (file, line), whats in found.items():
                print(f"{file}:{line}: {lines[file, line]}")
                if story != "Nothing gets here:":
                    print(f"    {', or '.join(whats)}")
                for what, identities in whats.items():
                    for who, occurrence in identities:
                        print(f"      {generic.said(who)}, occurrence {occurrence}: {what}")
    if unavailable:
        print(f"Missing C: {len(unavailable)} stopping placeholders, not native implementations.")
    print(f"{sum(v[0] == 2 for v in state.values())} of {len(state)} small mistakes are noticed")
    print(f"Mutation trials: {sum(v[0] != 0 for v in state.values())} reached, "
          f"{sum(v == (0, 0, 0, 0) for v in state.values())} unvisited, {sum(v[0] == 1 and not any(v[1:]) for v in state.values())} surviving, "
          f"{sum(v[1] for v in state.values())} unsupported, {sum(v[2] for v in state.values())} unreplayable, {sum(bool(v[3]) for v in state.values())} incomplete. A survivor alone is not a bug.")
    return 2 if any(any(v[1:]) for v in state.values()) else 0


def says_law(path, names):
    """Is one of these the name of a law?"""
    g = Program(path) if names else None
    return any(g.decls.get(m, " ")[0] == "law" for n in names for m in g.plan.all_called(n))


def which(path, only, names, seconds, keep, explain=None, inputs=False):
    if not CBMC:
        raise Mistakes("this takes the prover that comes with Kani: cargo install kani-verifier")
    from stops import Plain, stops
    takes = None if only or names else stack(path)          # that takes as long as all the rest, so it begins now
    check(g := Plain(path))
    look_at_all(g)
    check(g)
    only = one_of(g, only)
    missing = set(only) - {d[2] for d in g.fns("fn", "pub")}
    if missing:
        raise Mistakes(f"there is no function {', '.join(sorted(missing))}")
    if explain is not None:
        roots = one_of(g, [explain])
        if len(roots) != 1 or g.decls.get(roots[0], " ")[0] != "pub":
            raise Mistakes("--explain takes one public function")
        explain = roots[0]
        if only and explain not in only or names and Path(g.files[g.decls[explain][1] >> 16]).stem not in names:
            raise Mistakes("--explain needs a public function among those selected")
    from inputs import add
    said_ = []
    code = stops(CBMC, path, only, names, seconds, keep=keep, explain=explain, room=takes, plain=g, after=lambda x: inputs and said_.append(add(sys.modules[__name__], path, x)))
    print(*said_, sep="\n", end="\n" * bool(said_))
    return code


def stack(path):
    """`room` in a process of its own. Gives what to call with how deep calls go, for how much stack each function takes and for what leads to memory."""
    def job(told):
        all_ = room(path)
        return all_(told()), getattr(all_, "leads", [])
    return Beside(job).end


def room(path):
    """How much stack these functions take at most, with all that they call. The frames and the calls are those that the C
    compiler leaves in the finished code. Only what `extern` functions and the C library take is not in here."""
    from stops import DEEP, longest
    from names import WAITS
    TOLD.add(path)                                          # that is for whoever builds it
    g, other = ready(path), Program(path)
    look_at_all(other)
    adopt(g, other)                                         # what only laws ask for is asked about too
    if not CORES[0]:
        from once import on_one_core
        on_one_core(g)
    doors, js = {d[2]: d[2] for d in g.fns("pub") if g.has_door(d)}, [d for d in g.fns("pub") if not g.has_door(d)]
    more = js + [d for d in g.fns("fn") if d[2] == g.plan.first.called.get("main") or not doors and not js]
    if not doors and not more:
        return lambda how: {}                               # only laws, and those don't ship
    text = library(g, more)
    for d in more:                                          # nobody calls them, so the compiler would drop them
        doors[g.cname(d)] = d[2]
        text = text.replace(f"static {g.made[g.cname(d)]['head']}", g.made[g.cname(d)]["head"])
    from leads import POOL, frames as frames_, list_
    leads = POOL.submit(list_, sys.modules[__name__], g, text)                  # Clang has to look twice, and that takes as long as all the rest
    frames, calls = frames_(sys.modules[__name__], text)
    runs = {n for n in frames if n[:4] == "run_"}            # what `at once` hands out is called from in there, which none of these lines says
    for n in runs:
        frames[n] += sum(frames.get(x, 0) for x in ("many_", "turns_", "part_", "ahead_once_"))      # they are gone if no loop has that many turns
    if runs:
        calls["wait_"] = set()                              # see WAITS

    @cache
    def under(n):
        out, todo = set(), [n]
        while todo:
            new = calls[todo.pop()] - out
            out |= new
            todo += new
        return out

    @cache
    def most(n):
        ring = {m for m in under(n) if n in under(m)}       # they call each other, so all of them may be there DEEP times
        own = frames[n]
        if ring:
            more = max((frames[m] for m in ring & runs), default=0)
            plain = {m: re.sub(r"^f_|\..*$", "", m) for m in ring}
            how = min((x for m in ring if (x := deep.get(plain[m]))), default=None)
            if how and not more and set(plain.values()) <= how.on.keys():        # as deep as the number goes, and each time as far as it stays the same. What has no frame is a part of whoever calls it
                own = how.moves * longest(how.on, lambda n: max((frames[m] for m in ring if plain[m] == n), default=0))
            else:
                own = (min((deep[m] for m in (re.sub(r"^f_|^run_|_once\d+_at\d+$", "", m) for m in ring) if deep.get(m)), default=DEEP) + 1) * (max((frames[m] for m in ring - runs), default=0) + more)
        return own + max((most(k) for m in ring | {n} for k in calls[m] - ring), default=0)

    def all_(how):
        """With how deep the calls of those can go that call themselves."""
        deep.update(how)
        return {name: most(n) + (WAITS if "many_" in under(n) | {n} else 0) for n, name in doors.items() if n in frames}
    deep, all_.leads = {}, leads.result()
    return all_


def known(path, write=units):
    """The units of this program, with what was found out about it before, or what else `write` makes of it. Nothing if that takes the ordinary way."""
    from kept import NotKept, kept_library
    try:
        return kept_library(path, tables, write)
    except (NotKept, TooMuch, Wrong):
        return None


def unproved(g, path):
    """Nobody would find out otherwise. Of one program that is said again only if it gets worse: whoever writes it can't do anything about it."""
    odd, place = sum("lake build" in x for x in (g.slow or {}).values()), kept_in() / f"{hashlib.sha256(str(path.resolve()).encode()).hexdigest()[:40]}.unproved"
    if odd > int(was_kept(place) or 0):
        keep(place, str(odd).encode())
        print(f"{odd} loop{'s' * (odd > 1)} may do one turn at a time where many at once would be faster: the checker that proves it is not built. Run `lake build` in r/blocks", file=sys.stderr)


def ours_too(g, text):
    """Is a door called like something that the compiler makes for this very program? Whoever compiles the C would hear of it, and not know why."""
    for d in g.fns("pub"):
        if MADE.fullmatch(d[2]) and re.search(rf"(?<!DOOR\()(?<!\")\b{d[2]}\b", text):
            raise Mistakes(f"{g.where(d[1])}: {ITS_OWN.format(d[2])}")


WHERE = [None]                                              # where what is being built will lie


def shared(out):
    """How Clang makes a library. On a Mac it says in itself where it lies, and that isn't where it is made."""
    return ["-shared", *(["-install_name", str(WHERE[0] or out)] if sys.platform == "darwin" else [])]


def build(path, out, flags, whole_=False, without=(), parts=False):
    """With `parts` an object that is quick to make again after a change, but not as fast as one that is a single piece of C."""
    apart_ = out.suffix != ".c" and not whole_
    text = known(path) if apart_ else None if without else known(path, one)     # what is kept never has instructions in it: `cut` in kept.py leaves `fast` to `ready`
    text, g = text if isinstance(text, tuple) else (text, None)
    if not text:
        g = ready(path, without=without)
        try:
            text = library(g, apart=apart_)
        except TooMuch:
            if parts:
                raise Mistakes("this program is too large to be built in parts. Build it without --parts") from None
            return build(path, out, flags, True, without)
        check(g)
        if g.raw or g.devices:
            raise Mistakes(f"{', '.join([*g.raw, *sorted(g.devices)])}: what is `raw` ships only for a machine that you name, as in `--target arm64-bare -o NAME.elf` or `-o NAME.o`")
    unproved(g or text[0].parts.g, path)
    if out.suffix == ".c":
        ours_too(g, text)
        promised(g, text, out)
        return out.write_text(STYLE + "#define NOTES\n" * NOTES[0] + "#define TRIED\n" * TRIED[0] + text) and 0
    from leads import soon
    how = [*CLANG[1:], *(flags or ()), *LAST, *["-DNOTES"] * NOTES[0]]
    soon(sys.modules[__name__], g if isinstance(text, str) else text[0].parts.g, text, how)
    if apart_:
        def fail(said):
            raise Mistakes(disliked(said))
        with tempfile.TemporaryDirectory() as d:
            compiled(text, [*CLANG[1:], *SHIP(flags), "-fvisibility=default"], objects(path), d, out, AT_ONCE[0], fail, linked=("-r",) if parts else (*shared(out), "-fPIC"))
        bad = other(g, out)
        return build(path, out, flags, whole_, (*without, *bad), parts) if bad else promised(text[0].parts.g, text, out, how=how) or 0
    with tempfile.TemporaryDirectory() as d:
        c = Path(d, out.stem + ".c")
        c.write_text(text)
        compile_([*SHIP(flags), *apart(text), *shared(out), "-fPIC", "-fvisibility=default", "-o", out, c, *objects(path)])
    bad = other(g, out)
    return build(path, out, flags, whole_, (*without, *bad)) if bad else promised(g, text, out, how=how) or 0


def seen(path, names, flags, ran):
    """What `build` would ship, as text. The marks for the lines of R change nothing about it. `ran` is a command that uses
    the library, and then the counts say how often each part ran. Offsets of jumps are longer there, as counters need room."""
    g = ready(path)
    g.real = True
    text = library(g, marks=True)
    check(g)
    with tempfile.TemporaryDirectory() as d:
        c, s = Path(d, "show.c"), Path(d, "show.s")
        c.write_text(text)
        compile_([*SHIP(flags), *apart(text), "-fPIC", *LINES, "-S", *(["-mllvm", "-aarch64-enable-compress-jump-tables=false"] if ran else []), "-o", s, c])
        text, counts = s.read_text(errors=BYTES), None
        if ran:
            lib, out = Path(d, path.stem + ".dylib"), Path(d, "counts")
            more, extra = counted(text, out)
            s.write_text(more, errors=BYTES), c.write_text(extra)
            compile_(["-shared", "-fPIC", "-o", lib, s, c, *objects(path)])
            done = sp.run(ran.replace("{}", str(lib)), shell=True, stdout=sys.stderr, env=outside())
            if done.returncode or not out.exists():
                raise Mistakes(f"the command ended with {done.returncode}" if done.returncode else "the command did not use the library {}")
            counts = array("Q", out.read_bytes())
        print(*map(said, show(text, g.files, g.texts, one_of(g, names), counts)), sep="\n")
        if g.slow and not names and not ran:
            print("Loops that stay as they were written:", *(f"  {g.where(at)}: {said(why)}" for at, why in sorted(g.slow.items())), sep="\n")
    return 0


def clock(path, name, scenes, old, flags):
    """How long a function takes in a law, against the one in another file, or its fast body against its plain one. Both are there in four orders, so that none wins by
    where its code happens to lie, and each round has new numbers and an order of its own."""
    for scene in scenes:
        with tempfile.TemporaryDirectory() as d:
            sides = [layouts(old if i and old else path, name, scene, Path(d, str(i)), flags, i and not old) for i in range(2)]
            rounds, seed = [], random.getrandbits(32)
            while len(rounds) < 41:
                took, calls = {}, ctypes.c_uint64()
                for k in random.sample(range(3), 3):        # this one, the other one, and the other one once more, as a control
                    took[k] = sides[k > 0][(len(rounds) + k // 2) % 4](seed, calls)
                seed += 1
                if calls.value:
                    rounds.append((took[0] / took[1], took[2] / took[1], took[0] / calls.value, took[1] / calls.value))
                elif seed % 1000 == 0:
                    raise Mistakes(f"{scene} hardly ever gets to {name}")
        low, ratio, high, least, _, most, _, mine, _, _, other, _ = (sorted(x)[i] for x in zip(*rounds) for i in (13, 20, 27))     # the median, and between what it lies in 95 of 100 cases
        noise = max(0.01, 2 * (1 - least), 2 * (most - 1))
        says = ("too short for this clock, so time something that calls it many times" if min(mine, other) < 1000 else "faster" if high < 1 and 1 - ratio > noise else
                "slower" if low > 1 and ratio - 1 > noise else "no difference that this could see")
        print(f"{name} in {scene}: {mine:,.0f} ns a call, and {other:,.0f} {f'in {old.name}' if old else 'with the plain body'}. That is {ratio:.2f} [{low:.2f}, {high:.2f}], and that one against itself [{least:.2f}, {most:.2f}]: {says}")
    return 0


def layouts(path, name, scene, folder, flags, plain=False):
    g = ready(path, believe=True)                           # this only takes the time, and ships nothing
    if plain:
        if name not in g.ships:
            raise Mistakes(f"{name} has no fast body that ships, so there is nothing to compare. With --old it is the one in another file")
        g.ships.discard(name)
    names = [[m for m in g.plan.all_called(n) if (g.decls[m][0] == "law") == law] or [m for m in g.decls if not law and n in (m, said(m))] for n, law in ((name, False), (scene, True))]
    if not all(names):
        raise Mistakes(f"there is no function {name} or no law {scene} in {path}")
    if odd := next((x for x in names if len(x) > 1), None):
        raise Mistakes(f"there are several, so say which: {', '.join(f'{Path(g.where(g.decls[x][1])).stem}.{g.plan.written(x)}' for x in odd)}")
    (name,), (scene,) = names
    folder.mkdir()
    g.timed = name
    text, c, o, out = library(g, scene=g.decls[scene]), folder / "time.c", folder / "time.o", []
    check(g)
    c.write_text(text)
    compile_([*SHIP(flags), *apart(text), "-fPIC", "-c", "-o", o, c])
    names = re.findall(r" [tT] (\S+)$", sp.run(["nm", str(o)], capture_output=True, text=True).stdout, re.M)
    for i in range(4):
        order, lib = folder / f"order{i}", folder / f"{i}.dylib"
        order.write_text("\n".join(random.sample(names, len(names))))
        compile_(["-shared", "-o", lib, o, *objects(path), f"-Wl,-order_file,{order}"])
        out.append(ctypes.CDLL(str(lib)).time_of)
        out[-1].restype, out[-1].argtypes = ctypes.c_uint64, [ctypes.c_uint64, ctypes.POINTER(ctypes.c_uint64)]
    return out


def with_main(g, marks=False):
    """The C of a program that begins in `main`."""
    name = g.plan.first.called.get("main", "main")
    if name not in g.decls:
        raise Mistakes("there is no `main` here")
    d = g.decls[name]
    if d[0] != "fn" or d[3] or waits(d[5]) or d[4] and not word(g.type(d[4], d[1])):
        raise Mistakes("`main` takes nothing, does not wait, and gives a word or nothing")
    text = library(g, [d], marks)
    return text + '#line 1 "main.c"\n' * marks + f"int main(void) {{ showing = 1; {'return (int)' if d[4] else ''}{g.cname(d)}(); return 0; }}\n"


def run(path):
    g = ready(path)
    text = with_main(g)
    check(g)
    with tempfile.TemporaryDirectory() as d:
        c, exe = Path(d, "run.c"), str(Path(d, "run"))
        c.write_text(text)
        compile_([*SHIPPED, "-o", exe, c, *objects(path)])
        return sp.run([exe], env=outside()).returncode


TAKEN = {"explain": ("stops",), "inputs": ("stops",), "within": ("stops", "check"), "old": ("ask", "time"), "prove": ("ask",), "names": ("check", "stops", "safety", "doubt", "show"), "blocks": ("ask",), "keep": ("ask", "stops", "safety"), "flags": ("build", "show", "time", "where"), "ran": ("show", "where"), "runs": ("show",),
         "whole": ("build",), "parts": ("build",), "notes": ("build",), "tried": ("build",), "cores": ("build", "run", "show", "time", "stops", "safety", "check"), "js": ("build",), "wasm": ("build",), "target": ("build",), "before": ("build",), "o": ("build",)}       # what somebody asks for and nobody does would look as if it had been done


def no(what):
    """1 is for what is broken, so this is 2, as for a file that is no program."""
    return print(what, file=sys.stderr) or 2


def taken_over(path):
    """A file may declare a name that it had from another file before. That is right, but nobody should have to find it out, so it is said once."""
    from kept import place_of
    plan = next((p for (x, new, _), p in generic.PLANS.items() if not new and x == path.resolve()), None)
    place = place_of(path, "names")
    if plan:
        before = marshal.loads(was_kept(place) or marshal.dumps({}))
        now = plan.declared()
        for line in plan.taken_over(before):
            print(line, file=sys.stderr)
        if now != before:
            keep(place, marshal.dumps(now))


def main():
    begin()
    if sys.argv[1:2] == ["from-c"]:                         # it reads C, and no program
        from fromc import main as from_c
        return from_c(sys.argv[2:])
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("--believe-same", action="store_true", help="ship a fast body if `same` finds it the same")
    a.add_argument("what", choices=["run", "ask", "doubt", "stops", "safety", "check", "same", "build", "show", "time", "where", "held", "effects"])
    limits = a.add_mutually_exclusive_group()
    limits.add_argument("--no-extern", action="append", metavar="ENTRY", help="require ships no extern for this public function")
    limits.add_argument("--allow", choices=["none"], help="with build: exclude foreign code, devices, assembly and system randomness from S input")
    a.add_argument("file", type=Path)
    a.add_argument("law", nargs="*")
    a.add_argument("--old", type=Path)
    a.add_argument("--seconds", type=float, help="for each law, 1 if you do not say, and for each function that is asked about, 10")
    a.add_argument("--seed", type=int, default=0)
    a.add_argument("--within", type=float, metavar="SECONDS", help="stop after so many seconds and say what is known by then, easy questions first. The same command goes on from there")
    a.add_argument("--jobs", type=int, default=AT_ONCE[0], metavar="N", help="how many laws or questions at the same time")
    a.add_argument("--explain", metavar="ENTRY", help="with stops: show one public function's proof assumptions and open calls")
    a.add_argument("--inputs", action="store_true", help="with stops: run each function with an open check, and show what breaks it and whether C can do that")
    a.add_argument("--prove", type=int, default=0, metavar="N", help="also ask the prover, for arrays of up to N elements")
    a.add_argument("--in", dest="names", default="", metavar="NAME,NAME", help="with doubt, stops, safety and show --runs: only these files")
    a.add_argument("--blocks", action="store_true", help="name the blocks that no law reached")
    a.add_argument("--keep", type=Path, metavar="FILE.c", help="keep the C that was asked. With stops or safety a folder")
    a.add_argument("--flags", default="", help="for the C compiler, with build, show and where")
    a.add_argument("--ran", default="", metavar="COMMAND", help="with show and where: run this with {} as the library, and tell how often each part ran, or where the time goes")
    a.add_argument("--runs", type=Path, metavar="FOLDER", help="with show: what programs built with --tried left in that folder, which they do if LASER_RUNS=FOLDER is in their environment: sums that went round, and arms that nobody took")
    a.add_argument("--whole", action="store_true", help="with build: all of the program as one piece of C, however large, and nothing in it from a build before. That takes longer")
    a.add_argument("--parts", action="store_true", help="with build -o NAME.o, while you work on it: compile only what has changed. What ships is faster without")
    a.add_argument("--notes", action="store_true", help="with build: what you build says what each `note` says, on the error output. For somebody who looks for a mistake")
    a.add_argument("--tried", action="store_true", help="with build -o NAME.c: what the program gave to `poison` stops whoever touches it. For tests, compiled with -fsanitize=address")
    a.add_argument("--js", action="store_true", help="with build: a library whose functions JavaScript in Ibex can call. See js.py")
    a.add_argument("--wasm", type=Path, metavar="FOLDER", help="with build: the same for Node and browsers, as WebAssembly")
    a.add_argument("--target", metavar="MACHINE", help="with build: x86_64-linux, arm64-linux, x86_64-macos, arm64-macos, wasm32, or arm64-bare for a program with nothing under it")
    a.add_argument("--at", type=lambda x: int(x, 0), default=0x40080000, metavar="ADDRESS", help="with build --target arm64-bare: where the program lies in memory")
    a.add_argument("--cores", action="store_true", help="with build, run, show and time: `at once` uses several cores. Without this its turns run one after the other. With stops and check: say how much stack that takes")
    a.add_argument("--names", dest="before", default="", metavar="S_", help="with build -o NAME.h: this stands before each type and constant, for C that has such a name already. Functions keep theirs")
    a.add_argument("-o", type=Path, action="append", help="with build: where to. Say it twice, `-o NAME.c -o NAME.h`, and one command writes both")
    a = a.parse_intermixed_args()
    if (a.allow or a.no_extern) and (a.what != "build" or len(a.o or ()) != 1):
        return no("a builder limit requires build and a single output")
    outs, before = a.o or [None], a.before
    for a.o in outs:                                        # what --names says is for the header among them, if there is one
        a.before = before if len(outs) == 1 or a.o.suffix == ".h" or all(x.suffix != ".h" for x in outs) else ""
        if (code := looked(a)) or a.o is outs[-1]:
            return code


TEXTS = ".c", ".h", ".rs", ".mjs", ".mts"


def looked(a):
    """Does it, and looks meanwhile if anybody holds what has to be held: see held.py. If nobody does, nothing stays of what was built."""
    if a.what not in ("build", "run", "check", "stops", "safety") or not a.file.is_file():
        return does(a)
    if a.o and not a.o.parent.is_dir():
        return no(f"there is no folder {a.o.parent}")
    from held import Looking
    look, code, wrong, to = Looking(a.file), 2, [], (a.o, a.wasm)
    try:
        if a.what == "run":
            wrong = look.end()
        elif a.what == "build":                             # nobody sees what isn't finished, and what is wrong isn't there either, also if somebody ends this in between
            made = Path(tempfile.mkdtemp())
            a.o, a.wasm, WHERE[0] = to[0] and made / to[0].name, to[1] and made, to[0]
        code = 0 if wrong else does(a)
        if not wrong and (wrong := look.end(UNTIL[0])) is None:      # `stops` and `check` may have found something else, too. And what nobody knows yet is no yes
            code, wrong = code or 1, []
        if code and "has ended without an answer" in "".join(wrong):
            wrong = []                                      # another mistake has confused it, and that one has been told
    finally:
        look.stop()
        a.o, a.wasm = to
    if wrong:
        return print("\n".join(wrong), file=sys.stderr) or 2
    if a.what == "build":
        if not code:
            into = a.wasm or a.o.parent
            into.mkdir(parents=True, exist_ok=True)
            all_ = sorted(made.iterdir())
            if lost := [str(into / f.name) for f in all_ if f.suffix in TEXTS and (into / f.name).is_file() and not written_here(into / f.name)]:
                code = no(f"{' and '.join(lost)}: there is a file with this name that Laser hasn't written, so it stays as it is, and nothing is built. Take another name for one of the two")
            for f in all_ * (not code):
                move(f, into / f.name)
        shutil.rmtree(made, ignore_errors=True)
    return code


def does(a):
    if "-flto" in a.flags:
        a.flags += f" {linked('wasm32' if a.wasm else a.target or sys.platform)}"       # or Clang makes vectors of code without a loop after all
    for p in (a.file, a.old):
        if p and p.suffix == ".lsrr":
            return no(f"{p}: Laser's files end in .lsr since 29 December 2026. All in a repository at once: git ls-files '*.lsrr' | while read -r f; do git mv \"$f\" \"${{f%r}}\"; done")
        if p and not p.is_file():
            return no(f"there is no file {p}")
    if odd := [{"names": "--in", "before": "--names"}.get(n, f"-{'-' * (n != 'o')}{n}") for n, whom in TAKEN.items() if getattr(a, n) not in (None, "", 0, False) and a.what not in whom]:
        return no(f"{a.what} has no use for {' and '.join(odd)}")
    if a.within is not None and not 0 < a.within <= 86400:
        return no("--within is a number of seconds, more than 0 and at most a day")
    if a.what == "build" and a.o and a.o.suffix == ".lsr":
        return no(f"-o {WHERE[0] or a.o}: that is the name of a program. Say what is to be made, as in `-o {a.o.stem}.dylib`, .so, .o or .c")
    if a.wasm and a.target:
        return no("--wasm FOLDER is for JavaScript and says for which machine already. Without JavaScript it is `--target wasm32 -o NAME.wasm`")
    if a.cores and (a.wasm or a.target == "wasm32"):
        return no("WebAssembly has one core here, so --cores says nothing")
    if a.law and a.what in ("build", "run", "where"):
        return no(f"{a.what} takes all of the file, so {', '.join(a.law)} says nothing here")
    if a.what == "build" and not (a.o or a.wasm):
        return no("build needs to know where to: -o NAME.dylib, .c, .o, .h or .rs")
    if a.parts and (a.o is None or a.o.suffix != ".o" or a.whole or a.target or a.js or a.wasm):
        return no("--parts is for `-o NAME.o` on this machine, without --whole and --target")
    if a.notes and (a.js or a.wasm or a.target or a.o and a.o.suffix not in (".o", ".c", ".dylib", ".so")):
        return no("--notes is for a program or library in C on this machine")
    if a.tried and (a.js or a.wasm or a.target or a.parts or a.o and a.o.suffix != ".c"):
        return no("--tried is for `-o NAME.c`, which you compile with -fsanitize=address together with your program")
    if a.before and (a.o is None or a.o.suffix != ".h" or not re.fullmatch(r"[A-Za-z]\w*", a.before)):
        return no("--names is for `-o NAME.h`, and what it says has to be the beginning of a name, as in `--names S_`")
    global BELIEVE
    BELIEVE = a.believe_same
    AT_ONCE[0], CORES[0], NOTES[0], TRIED[0], ANEW[0], UNTIL[0] = max(1, a.jobs), a.cores, a.notes, a.tried, a.whole, time.monotonic() + a.within if a.within else None
    sys.setrecursionlimit(10_000)                           # a long `else if` is as deep as it is long
    gc.set_threshold(100_000, 50, 50)                       # Python looks for circles that nobody can reach, and trees have none
    try:
        if a.allow or a.no_extern:
            from effects import restricted
            return restricted(sys.modules[__name__], a)
        if a.what == "effects":
            from effects import report
            return report(sys.modules[__name__], a.file, a.law)
        if a.what == "ask":
            return ask(a.file, a.law, a.old, 1.0 if a.seconds is None else a.seconds, a.seed, a.prove, a.blocks, a.keep)
        if a.what == "doubt":
            more = [Path(x) for x in a.law if x.endswith(a.file.suffix)]
            return doubt([a.file, *more], [x for x in a.law if not x.endswith(a.file.suffix)], only_in(a.file, a.names), a.seconds or 1.0, a.seed)
        if a.what == "check" or a.what == "stops" and says_law(a.file, a.law):       # what a law says takes runs as well
            if a.explain is not None:
                raise Mistakes("--explain is for stops on functions, without laws")
            from check import check as all_
            return all_(sys.modules[__name__], a.file, a.law, only_in(a.file, a.names), a.seconds, seed=a.seed, strict=a.what == "stops")
        if a.what == "safety":
            from safety import report
            return report(sys.modules[__name__], a.file, a.law, only_in(a.file, a.names), 10 if a.seconds is None else a.seconds, a.keep)
        if a.what == "stops":
            return which(a.file, a.law, only_in(a.file, a.names), a.seconds or 10, a.keep, a.explain, a.inputs)
        if a.what == "held":
            from held import listed
            return 0 if listed(a.file) else check(Program(a.file)) or 2
        if a.what == "same":
            return alike(a.file, a.law, a.seconds or 60)
        if a.what == "time":
            if len(a.law) < 2:
                raise Mistakes("time FILE NAME LAW [--old OTHER]: a function, a law that calls it, and a file with another version of both. Without one, its fast body against its plain one")
            return clock(a.file, a.law[0], a.law[1:], a.old, a.flags.split())
        if a.what == "where":
            from where import where
            return where(sys.modules[__name__], a.file, a.flags.split(), a.ran)
        if a.what == "show" and a.runs:
            from left import told
            whole, only = Program(a.file), a.names.split(",") if a.names else []
            return print("\n".join(told(a.runs, {f: x.split("\n") for f, x in zip(whole.files, whole.texts) if (f in only if only else not f.startswith("std/"))}))) or 0
        if a.what == "show":
            return seen(a.file, a.law, a.flags.split(), a.ran)
        if a.what == "build" and (a.js or a.wasm):
            from js import for_whom
            return for_whom(sys.modules[__name__], a)
        if a.what == "build" and a.o and a.o.suffix in (".h", ".rs"):
            from bind import BEFORE, bind
            BEFORE[0] = a.before
            return bind(sys.modules[__name__], a.file, a.o)
        flags = [*SHIP(a.flags.split()), "-DNOTES"] if a.notes else a.flags.split()
        if a.parts:
            return build(a.file, a.o, flags, parts=True)
        from targets import build_for, machine, native
        to = a.what == "build" and a.o and a.o.suffix != ".c" and (a.target or a.o.suffix == ".o" and machine() or not a.flags and native())
        if to:
            return build_for(sys.modules[__name__], a.file, a.o, flags, to, at=a.at)
        return build(a.file, a.o, flags, a.whole) if a.what == "build" else run(a.file)
    except Mistakes as e:
        return print(said(str(e)), file=sys.stderr) or 2
    except Wrong as e:                                      # nobody on the way knew which file that is
        with suppress(Exception):
            e = f"{Program(a.file).where(e.at)}: {said(e.what)}"
        return print(e, file=sys.stderr) or 2
    except RecursionError:
        return print("something in here is nested too deeply", file=sys.stderr) or 2
    finally:
        with suppress(OSError, ValueError, EOFError, TypeError):
            taken_over(a.file)


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Exception as e:                                  # a mistake in here, or a full disk. 1 would say that something is wrong with the program
        if isinstance(e, NotText):
            sys.exit(print(e, file=sys.stderr) or 2)
        if isinstance(e, OSError) and e.errno == errno.ENOSPC:
            sys.exit(print("the disk is full, so this isn't done", file=sys.stderr) or 2)
        traceback.print_exc()
        sys.exit(2)
