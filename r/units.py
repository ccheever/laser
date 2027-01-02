"""One program as several C files, so that they are compiled side by side, and only those anew that a change has touched: LLP 0068.006.

- A unit has functions that stand near each other in the source, and copies of the small ones that they call, so the C compiler can still put those into their callers. Where a unit
  ends depends on names only, so a change in a body moves nothing to another unit.
- A check says where it stands by the function it is in and the line in there. So a line more at the top of a file changes no other unit. Only the main unit knows where each function begins.
- What a unit gives is kept by what its text is, see disk.py.

A program that is small has one unit, and the C compiler sees all of it at once. `--whole` asks for that in any case."""
import hashlib
import os
import re
import shutil
import subprocess as sp
import sys
from bisect import bisect_right
from contextlib import suppress
from pathlib import Path

from disk import cache, have, keep
from fold import alike, like_a_part, renamed, shape
from joins import LIBM, WATCHED, settled
from rings import back, turning
from syntax import Wrong

HERE = Path(__file__).resolve().parent
SMALL, LEAST, MOST = 2500, 24_000, 96_000                   # letters of C: a function of which others get a copy, and how much a unit has
ALONE = 48_000                                              # a program with less than this isn't split
if "LASER_UNITS" in os.environ:                             # for tests: units of a few functions, also in a small program
    SMALL, LEAST, MOST, ALONE = map(int, os.environ["LASER_UNITS"].split(","))
WORDS, CODES = re.compile(r"[A-Za-z_]\w*"), re.compile(r"\bAT\$(\d+)")      # no name of a program has a $


class TooMuch(Exception):
    """More functions or lines than a unit can tell apart. Then the program is one C file."""


def door(name):
    return name + " as C sees it"


def end(name):
    return name + " for C"


class Parts:
    """The C of a library in pieces, each with its name: see `library` in laws.py. `known` has what was found out about a piece before: the names it uses, the places that its checks speak of, in the order in
    which they come, a hash that stays the same when these move, how long it is, and its shape if somebody needed that: see fold.py. `functions` has what `g.made` knows of them, `starts` where
    declarations begin, and `copies` which functions are copies for some types."""

    def __init__(self, g, more, functions, walls, finals, once, shared, known={}, copies=()):
        self.g, self.more, self.functions, self.walls, self.finals, self.once, self.shared, self.pieces = g, more, functions, walls, finals, once, shared, dict(known)
        self.copies, self.to, self.after, self.ways = copies, {}, {}, None      # and what `fold` took away: which name stands for it now
        self.starts = getattr(g, "starts", None) or sorted({g.decls[n][1] for n in g.order} | {b[1] for blocks in g.turned.values() for b in blocks} | {i << 16 for i in g.first})
        self.base = '#define SHIP 1\n#include "rt.h"'        # js_units.py has another one
        self.texts = {**shared, **{door(n): x for n, x in walls.items()}, **{end(n): x for n, x in finals.items()}}

    def written(self, name):
        x = self.functions.get(name) if name not in self.shared else None
        return f"{x['head']} {{\n{x['text']}\n}}" if x else self.texts[name]

    def text(self, name):
        head, begin, rest = self.now(name, self.written(name)).partition("{\n" if name in self.functions else "\0")
        return head + begin + turning(rest, self.back(name))

    def back(self, name):
        """Those of its calls that may lead back to this function: see rings.py."""
        if self.ways is None:
            self.ways = back({n: {self.to.get(m, m) for m in x["calls"]} for n, x in self.functions.items()})
        return self.ways.get(name, [])

    def head(self, name):
        return self.now(name, self.functions[name]["head"])

    def used(self, text):
        """The names in a piece of C that are declared in another one. A function of C's may have the name of some variable in here, `t1`, so it has to be called."""
        return {x for x in set(WORDS.findall(text)) if (x in self.shared or x in self.functions) and (self.shared.get(x, "")[:7] != "extern " or re.search(rf"\b{x}\(", text))}

    def split(self, code):
        at = code & 0xffffff
        start = self.starts[bisect_right(self.starts, at) - 1]
        if at - start >= 1 << 14:
            raise TooMuch
        return start, at - start | code >> 24 << 24

    def loose(self, name):
        """Its text, wherever it stands, and the places that it speaks of."""
        text, spots = self.written(name), {}

        def one(m):
            start, rest = self.split(int(m[1]))
            return f"AT${spots.setdefault(start, len(spots))}.{rest}"
        return CODES.sub(one, text), list(spots)

    def piece(self, name):
        """What it uses, its places, its hash, how long it is and its shape."""
        if name not in self.pieces:
            same, spots = self.loose(name)
            self.pieces[name] = self.used(same) - {name}, spots, hashlib.sha256(same.encode()).hexdigest(), len(same), shape(name, same, self) if self.copies else None
        return self.pieces[name]

    def __contains__(self, name):
        return name in self.shared or name in self.functions

    # Copies that are equal in C are there once: see fold.py.
    def look(self, name):
        x = self.piece(name)
        if x[4] is None:                                    # it is from a time when this program had no copies
            self.pieces[name] = x = *x[:4], shape(name, self.loose(name)[0], self)
        return None if name in self.functions and name not in self.copies or like_a_part(name) else x[4][0], x[4][1], x[1]

    def fold(self):
        if self.copies & self.functions.keys():
            self.to = alike([*self.functions, *map(door, self.walls), *map(end, self.finals)], self.look)
            self.functions = {n: x for n, x in self.functions.items() if n not in self.to}

    def lists(self):
        """Does anything that goes out have a list?"""
        seen, todo = set(), [*self.functions, *map(door, self.walls), *map(end, self.finals)]
        while todo:
            n = todo.pop()
            if n not in seen:
                seen.add(n)
                todo += self.piece(n)[0]
        return any(n.startswith("G_") for n in seen)

    def now(self, name, text):
        return renamed(text, lambda m: self.to.get(m[0], m[0])) if self.to and any(n in self.to for n in self.piece(name)[0]) else text

    def uses(self, name):
        if name not in self.after:
            self.after[name] = {self.to.get(n, n) for n in self.piece(name)[0]}
        return self.after[name]

    def hash(self, name):
        x, ways = self.piece(name), self.back(name)
        gone = sorted((n, self.to[n]) for n in x[0] if n in self.to)
        return hashlib.sha256(repr((x[2], gone, ways)).encode()).hexdigest() if gone or ways else x[2]

    def size(self, name):
        return self.piece(name)[3]


def named(g):
    """The types, tables and helpers that a program has written so far."""
    name = lambda text: re.search(r"(\w+)( __attribute__\(\(vector_size\(\d+\)\)\))?;\s*$", text)[1]
    mine = {**{name(x): x for x in g.types}, **g.consts, **g.helpers}
    for n in sorted(g.externs.keys() & mine.keys()):
        at = next(d[1] for d in g.fns("extern") if g.cname(d) == n)
        raise Wrong(at, f"{g.where(at)}: what S makes has a {n} of its own, so this one needs another name")
    return {**mine, **g.externs}


def split(parts):
    """The names of the functions in each unit. One that a single other function calls goes where that one is, because the C compiler nearly always puts it in there."""
    size = parts.size
    if sum(map(size, parts.functions)) < ALONE:
        return [list(parts.functions)]
    callers = {}
    for n in parts.functions:
        for m in parts.functions.keys() & parts.uses(n):
            callers.setdefault(m, []).append(n)
    home, much = {n: n for n in parts.functions}, {n: size(n) for n in parts.functions}

    def top(n):
        while home[n] != n:
            n = home[n]
        return n
    for n in sorted(parts.functions, key=lambda n: (parts.functions[n]["at"], n)):
        to = top(callers[n][0]) if len(callers.get(n, ())) == 1 else n
        if to != n and much[to] + much[n] <= MOST // 2:     # or a `main` that calls everything would have everything
            home[n], much[to] = to, much[to] + much[n]
    home = {n: top(n) for n in home}
    families = {}
    for n in sorted(parts.functions, key=lambda n: (parts.functions[n]["at"], n)):
        families.setdefault(home[n], []).append(n)
    out, now, much, file = [], [], 0, None
    for first in sorted(families, key=lambda n: (parts.functions[n]["at"], n)):
        at, more = parts.functions[first]["at"] >> 16, sum(map(size, families[first]))
        if now and (much + more > MOST or much > LEAST and (at != file or hashlib.sha256(first.encode()).digest()[0] < 24)):
            out.append(now)
            now, much = [], 0
        now += families[first]
        much, file = much + more, at
    return out + [now] * bool(now)


def copied(parts, mine):
    """The functions of other units that this one gets a copy of, and those that it only calls."""
    copies, called, todo, there, room = [], set(), [(n, 0) for n in mine], set(mine), LEAST
    while todo:
        n, deep = todo.pop(0)
        for m in sorted(parts.functions.keys() & parts.uses(n)):
            if m in there:
                continue
            x = parts.functions[m]
            much = parts.size(m)
            if not x["head"].startswith(("ALONE", "APART")) and ("INLINE" in x["head"] or "always_inline" in x["head"] or deep < 3 and much <= SMALL and much <= (room + MOST if much <= SMALL // 2 else room)):
                room -= much                                # or one that calls everything would have a copy of everything
                there.add(m)
                copies.append(m)
                todo.append((m, deep + 1))
            else:
                called.add(m)
    return copies, sorted(called - there)


def needed(parts, names):
    """What pieces of C that use these names need: types, tables, helpers. Each after those that it needs itself, and in an order that depends on nothing else."""
    out = {}

    def put(names):
        for n in sorted(x for x in names if x in parts.shared):
            if n not in out:
                out[n] = None
                put(parts.uses(n))
                del out[n]
                out[n] = None
    put(names)
    return list(out)


class Unit:
    """`key` says what is in it, `starts` which places its checks speak of, and `text` is its C, which is only written if nobody has compiled it yet."""

    def __init__(self, parts, number, top, pieces, called, seen, end=""):
        """`pieces` are names, each with how it is written: "" as it is, "mine", or "copy"."""
        self.parts, self.number, self.top, self.pieces, self.called, self.seen, self.end = parts, number, top, pieces, called, seen, end
        spots = dict.fromkeys(s for n, _ in pieces for s in parts.piece(n)[1])
        if len(spots) >= 1 << 10:
            raise TooMuch
        self.starts = {s: k for k, s in enumerate(spots)}
        about = [(n, how, n in seen, parts.hash(n), [self.starts[s] for s in parts.piece(n)[1]]) for n, how in pieces]
        self.key = hashlib.sha256(repr((top, about, [parts.head(n) for n in called], end)).encode()).hexdigest()

    def text(self):
        parts = self.parts

        def one(m):
            start, rest = parts.split(int(m[1]))
            return str(rest | self.starts[start] << 14)

        def way(n, how, t):
            return t if not how else "static " + (t if "inline" in t.split("(")[0].lower() else "inline " + t) if how == "copy" else f"HIDDEN {bare(t)}" if n in self.seen else f"static {t}"
        heads = [way(n, how, parts.head(n)) + ";" for n, how in self.pieces if how] + [f"HIDDEN {bare(parts.head(n))};" for n in self.called]
        first = [parts.text(n) for n, how in self.pieces if n in parts.shared]
        rest = [way(n, how, parts.text(n)) for n, how in self.pieces if n not in parts.shared]
        return CODES.sub(one, "\n".join([*self.top, *first, *heads, self.end, *rest])) + "\n"


def units(parts, tables):
    """All units of a library, the main one last."""
    parts.g.grows = parts.lists()
    parts.fold()
    groups, out = split(parts), []
    links = [copied(parts, mine) for mine in groups]
    seen = {n for _, called in links for n in called}       # what other units call. The rest is `static`, and then C puts what is called once into its caller
    top = lambda number: [f"#define UNIT {number}u", *["#define ONCE"] * parts.once, *["#define LOOKED , used"] * any(x["head"].startswith("ALONE") for x in parts.functions.values()), parts.base, *(x for x in parts.more if parts.g.grows or "lists.h" not in x)]
    for mine, (copies, called) in zip(groups, links):
        walls = [door(n) for n in mine if n in parts.walls]
        need = needed(parts, set().union(*(parts.uses(n) for n in [*mine, *copies, *walls]), *(parts.used(parts.head(n)) for n in called)))
        number = int.from_bytes(hashlib.sha256(" ".join(mine).encode()).digest()[:4], "big") or 1
        out.append(Unit(parts, number, top(number), [*((n, "") for n in need), *((n, "mine") for n in mine), *((n, "copy") for n in copies), *((n, "") for n in walls)], called, seen))
    if len({u.number for u in out}) < len(out):
        raise TooMuch
    ends = [end(n) for n in sorted(parts.finals)]
    main = [(n, "") for n in [*needed(parts, set().union(*(parts.uses(n) for n in ends))), *ends]]
    out.append(Unit(parts, 0, [], main, [], seen))
    rows, starts = [], []
    for u in out:
        rows.append(f"{{{u.number}u, {len(starts)}}}")
        starts += u.starts
    return [*out[:-1], Unit(parts, 0, [tables(parts.g), *top(0)], main, [], seen, f"""static const struct {{ u32 unit, from; }} units_[] = {{{', '.join(rows)}}};
static const int starts_[] = {{{', '.join(map(str, starts)) or '0'}}};
_Noreturn __attribute__((cold)) HIDDEN void stops_(u32 unit, int code) {{
    u32 k = 0;
    while (units_[k].unit != unit) k++;
    stops(starts_[units_[k].from + (code >> 14 & 1023)] + (code & 16383) + (code >> 24 << 24));
}}""")]


def one(parts, tables):
    """All of it as a single C file, which is what ships, and the program."""
    parts.g.grows = parts.lists()
    parts.fold()
    mine = parts.functions
    walls, ends = [door(n) for n in parts.walls if n in mine], [end(n) for n in parts.finals]
    need = needed(parts, set().union(*(parts.uses(n) for n in [*mine, *walls, *ends])))
    text = [tables(parts.g), *["#define ONCE"] * parts.once, *["#define LOOKED , used"] * any(x["head"].startswith("ALONE") for x in mine.values()),
            *re.sub(r'(?m)^#include "', f'#include "{HERE}/', "\n".join([parts.base, *(x for x in parts.more if parts.g.lists() or "lists.h" not in x)])).split("\n"),
            *map(parts.text, need), *(f"static {parts.head(n)};" for n in mine), *(f"static {parts.text(n)}" for n in mine), *map(parts.text, ends), *map(parts.text, walls)]
    parts.g.gone, parts.g.finals = parts.to, parts.finals
    return CODES.sub(r"\1", "\n".join(text)) + "\n", parts.g


def bare(head):
    """`inline` in C is no promise that the function is there for others. A unit's own functions are."""
    name = head.split("(")[0]
    return re.sub(r"^((INLINE|inline|__attribute__\(\(always_inline\)\)) )+", "", head) if "nline" in name else head


# What was compiled before.
def compiler():
    """What stands behind `clang`, so that another version is another key. On a Mac `clang` only looks for the one to start, and that takes a third of the time."""
    first = shutil.which("clang")
    if not first:
        raise FileNotFoundError("there is no clang")
    stamp = lambda p: f"{p} {os.stat(p).st_mtime_ns} {os.stat(p).st_size}"
    link = "/var/db/xcode_select_link"
    now = f"{stamp(first)} {os.readlink(link) if os.path.islink(link) else ''} {os.environ.get('SDKROOT', '')} {os.environ.get('DEVELOPER_DIR', '')}"
    if sys.platform != "darwin" or first != "/usr/bin/clang":
        return first, now, None
    known = cache() / "clang"
    with suppress(OSError):                                 # nobody has kept it yet
        was, _, rest = known.read_text(errors="replace").partition("\n")
        real, _, rest = rest.partition("\n")
        sdk, _, mark = rest.partition("\n")
        if was == now and os.path.exists(real) and stamp(real) == mark:
            return real, mark, sdk
    say = lambda *a: sp.run(["xcrun", *a], capture_output=True, text=True).stdout.strip()
    real, sdk = say("-f", "clang"), say("--show-sdk-path")
    if not real or not sdk:
        return first, now, None
    keep(known, f"{now}\n{real}\n{sdk}\n{stamp(real)}".encode())
    return real, stamp(real), sdk


PLAIN = re.compile(r"-(Wl,\S+|l[\w.+-]+|L\S+|[cwSI]|(?!\S*(?:profile|plugin|module|file|list|config))(?:[gfm][\w=.,+-]*|W[\w=.+-]*)|O\w*|[DU]\w+(?:=\S*)?|std=[\w:]+|-target=[\w.-]+|nostdlib\w*|isystem|Xclang|mllvm|vectorize-slp=false|inline-max-stacksize=\d+)")


def lasting(flags):
    """Do these flags say all that they mean? With one like `-include x.h` the file can be another one tomorrow, and the command stays the same. Then nothing is kept."""
    return all(PLAIN.fullmatch(x) and not os.path.exists(x.split("=")[-1]) for x in flags if x not in (str(HERE), str(HERE / "wasm")))


def around():
    """What Clang takes from the environment."""
    return [os.environ.get(x) for x in ("SDKROOT", "DEVELOPER_DIR", "CPATH", "C_INCLUDE_PATH", "CCC_OVERRIDE_OPTIONS", "MACOSX_DEPLOYMENT_TARGET")]


def headers():
    return b"".join(p.read_bytes() for p in sorted([*HERE.glob("*.h"), *HERE.glob("wasm/*.h")]))


def compiled(units, flags, more, d, out, jobs, fail, other=None, placed=("-fPIC",), linked=("-shared", "-fPIC"), odd=()):
    """Compile each of these if nobody has yet, side by side, and link them. `more` are other things for the linker. Gives how many were new. `other` is a compiler for another kind of machine."""
    clang, mark, sdk = (other, f"{other} {os.stat(other).st_mtime_ns} {os.stat(other).st_size}", None) if other else compiler()
    env = {**os.environ, "SDKROOT": sdk} if sdk else dict(os.environ)
    base, lasts = hashlib.sha256(repr((mark, around(), os.uname().machine, flags)).encode() + headers()), lasting(flags)       # one `clang` can write code for several machines, and by itself for the one it runs on
    objects, taken, running, waiting, wrong = [], [], [], [], []
    for i, u in enumerate(units):
        h = base.copy()
        h.update(u.key.encode())
        o = cache() / f"{h.hexdigest()[:40]}.o"
        c, mine = Path(d, f"{i}.c"), Path(d, f"{i}.o")
        objects.append(mine)
        if i not in odd and lasts and have(o, mine):
            taken.append(i)
            continue
        mine.unlink(missing_ok=True)
        c.write_text(u.text())
        waiting.append(([clang, *flags, *placed, WATCHED, "-c", "-o", str(mine), str(c)], mine, o))
    new = len(waiting)
    waiting.sort(key=lambda x: -os.path.getsize(x[0][-1]))                 # the longest first
    while waiting or running:
        while waiting and len(running) < jobs:
            cmd, mine, o = waiting.pop(0)
            running.append((sp.Popen(cmd, env=env, stderr=sp.PIPE, text=True), cmd, mine, o))
        job, cmd, mine, o = running.pop(0)

        def again(how, cmd=cmd):
            done = sp.run([*(x for x in cmd if x != WATCHED), *how], env=env, stderr=sp.PIPE, text=True)
            return done.returncode, done.stderr
        said = job.communicate()[1]
        code, said = settled(job.returncode, said, again, mine)
        if code:
            wrong.append(said)
        elif lasts:
            keep(o, mine.read_bytes())
    if wrong:
        fail("\n".join(wrong))
    done = sp.run([clang, *flags, *linked, "-o", str(out), *map(str, objects), *map(str, more), *([] if other else LIBM)], env=env, stderr=sp.PIPE, text=True)
    if done.returncode and not odd and (odd := [i for i in taken if str(objects[i]) in done.stderr]):      # somebody cut them off, so they are made again
        return compiled(units, flags, more, d, out, jobs, fail, other, placed, linked, odd)
    if done.returncode:
        fail(done.stderr)
    return new
