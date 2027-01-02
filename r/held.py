"""What `build`, `run`, `check` and `stops` say about who holds what, and `laser.py held FILE`, which lists what is only said. How it is found out stands in holds.py, and why in LLP 0068.028.000.

Only a program where some function `holds` something is looked at. That happens in a process of its own, beside the build, and what was found is kept until a file of the program or this
compiler is another one. A build waits for it at its end, and what it has written goes away again if something is wrong."""
import hashlib
import json
import marshal
import os
import re
import select
import signal
import sys
import time
import zlib
from bisect import bisect_right
from contextlib import suppress
from pathlib import Path
from traceback import extract_tb

from abreast import tried
from adds import shown
from generic import STD, plainly, said
from kept import FORM, NotKept, before, compiler_hash, opened, place_of, still
from names import line_in, nodes
from program import Program
from syntax import Wrong
from disk import cache, keep, text_of, was_kept

MOST, MANY_IN_C = 25, 12                                                   # so many mistakes are told of one file
USES, HOLDS = re.compile(r"^use[ \t]+(\w+)", re.M), re.compile(r"^[^/\n]*\bholds[ \t]+\w", re.M)      # not in a comment


def files(path):
    """The files of a program and what they say."""
    out, todo = {}, [path.resolve()]
    while todo:
        p = todo.pop()
        if p not in out:
            try:
                out[p] = text_of(p, "replace")
            except OSError:                                 # then it is one of the library, if it is any
                out[p] = ""
                todo += [STD / p.name] * (p.parent != STD)
            todo += [p.parent / (n + p.suffix) for n in USES.findall(out[p])]
    return out


class Looking:
    """Somebody looks who holds what, while the rest goes on."""

    def __init__(self, path):
        texts, self.path, self.child, self.got = files(path), path, None, []
        if not any(HOLDS.search(t) for t in texts.values()):
            return
        h = hashlib.sha256(compiler_hash() + str(path).encode())
        for p, text in sorted(texts.items()):
            h.update(hashlib.sha256(f"{p}\n{text}".encode()).digest())
        self.place, self.got = cache() / f"{h.hexdigest()[:40]}.held", None
        with suppress(ValueError):
            self.got = json.loads(was_kept(self.place) or "null")
        if self.got is None and hasattr(os, "fork"):
            sys.stdout.flush(), sys.stderr.flush()
            out, in_ = os.pipe()
            pid = os.fork()
            if not pid:
                got = b""
                try:
                    os.close(out)
                    got = json.dumps(found(path)).encode()
                except BaseException as e:                  # then the first process says what happened
                    got = json.dumps({"failed": f"{type(e).__name__}: {e}, {' < '.join(f'{t.name} {Path(t.filename).name}:{t.lineno}' for t in extract_tb(e.__traceback__)[:-7:-1])}"}).encode()
                finally:                                    # nothing of the parent is to be ended here
                    with os.fdopen(in_, "wb") as f:
                        f.write(got)
                    os._exit(0)
            os.close(in_)
            self.child = pid, out

    def stop(self):
        """Nobody wants to know any more."""
        if self.child:
            pid, out = self.child
            self.child = None
            os.close(out)
            with suppress(ProcessLookupError):
                os.kill(pid, signal.SIGKILL)
            os.waitpid(pid, 0)

    def end(self, until=None):
        """What is wrong, once that is known. Nothing if there is another mistake in the program, which the rest tells. None if it isn't known at `until`, by `time.monotonic()`, and then it says so."""
        if self.child and until and not select.select([self.child[1]], [], [], max(0, until - time.monotonic()))[0]:
            self.stop()
            print("Who holds what is not known yet")
            return None
        if self.child:
            (pid, out), self.child = self.child, None
            with os.fdopen(out, "rb") as f:
                got = f.read()
            os.waitpid(pid, 0)
            if not got or got.startswith(b'{"failed'):
                why = f" ({json.loads(got)['failed']})" if got else ""
                return [f"whoever looks who holds what has ended without an answer{why}. That is a mistake in the tool"]
            self.got = json.loads(got)
        elif self.got is None:
            self.got = found(self.path)
        else:
            return self.got
        if self.got is not None:
            keep(self.place, json.dumps(self.got).encode())
        return self.got or []


def found(path):
    """Each mistake as a line, or None if this is no program."""
    sys.setrecursionlimit(10_000)
    with suppress(NotKept, Wrong):
        return once_more(path)
    return anew(path)


def anew(path):
    """The same without anything from before."""
    g = Program(path)
    try:
        return None if g.errors else lines(looked(g))
    except Wrong as e:
        return [f"{g.where(e.at)}: {said(e.what)}"]


def looked(g):
    from holds import Holds, part
    p = Holds(g, {n: part(d, g.claimed.get(n, ())) for n, d in g.decls.items()})
    p.run()
    return p


def relocated(what, move):
    """Keep both sites relative to their declarations until the diagnostic is printed."""
    # @ref LLP 0068.036.002#execution-and-assessment — a line number embedded in cached text goes stale.
    if isinstance(what, tuple):
        reason, origin, site, owners = what
        return reason, move(origin), move(site), owners
    return what


class Before:
    """What was found out about each function the last time, as far as that still counts. A function is as it was if all that it asked for is, and if it knows the same of those that it calls.
    Lines are kept as so many from the start of a declaration."""

    def __init__(self, g, led=None, ways=None, all_=None):
        self.g, self.led, self.ways, self.all, self.asked, self.stays = g, led or {}, ways or {}, all_, {}, set()
        self.of = {}
        for w in self.ways:
            self.of.setdefault(w[0], []).append(w)

    def good(self, n, names):
        return self.g.as_it_was(n, names)

    def leads(self, n):
        names, leads = self.led.get(n, ((), None))
        return leads if leads is not None and self.good(n, names) else None

    def still(self, p, group):
        """Is all known of these that call each other? Then `p` has it now."""
        ways = [w for n in group for w in self.of.get(n, ())]
        if not all((n, ()) in self.ways and self.ways[n, ()][1] == sorted(group) for n in group) or not all(self.good(w[0], self.ways[w][0]) for w in ways):
            return False
        others = {c for w in ways for c in self.ways[w][3] if c[0] not in group}
        p.solve(sorted(c for c in others if c not in p.known))
        if any(c not in self.stays and (c not in self.ways or self.known(c).key() != p.known[c].key()) for c in others):
            return False
        for w in ways:
            _, _, _, calls, told, wrong = self.ways[w]
            p.known[w] = self.known(w)
            p.does[w] = calls, {(self.at(a), about, older, *(self.when(x) if type(x) is tuple else x for x in more_)): (self.at(at), relocated(what, self.at), self.when(when), *more) for (a, about, older, *more_), (at, what, when, *more) in told}, [(self.at(at), x) for at, x in wrong]
        self.stays.update(ways)
        return True

    def known(self, way):
        from holds import Known
        k = Known()
        for x, v in zip(FIELDS, self.ways[way][2]):
            setattr(k, x, v)
        k.collects, k.needs = self.when(k.collects), {n: (self.at(at), what, self.when(when)) for n, (at, what, when) in k.needs.items()}
        return k

    def at(self, x):
        return self.g.begins[x[0]] + x[1]

    def when(self, x):
        return x and (self.at(x[0]), x[1])

    def loose(self, at):
        g = self.g
        start = g.starts[bisect_right(g.starts, at) - 1]
        return g.whose[start], at - start

    def now(self, p):
        """The same for the next time."""
        led, ways, sums = {}, {}, lambda what: [(m, self.g.sum(*m)) for m in sorted({**self.asked[what].names, what[0]: True}.items())]
        when = lambda x: x and (self.loose(x[0]), str(x[1]))
        for n, leads in p.leads_to.items():
            led[n] = (sums((n, None)), leads) if (n, None) in self.asked else self.led[n]
        for group in p.together:
            for w in {(n, ()) for n in group} | {w for w in p.seen if w[0] in group}:
                if w in self.stays:
                    ways[w] = self.ways[w]
                elif not self.asked[w].odd:
                    k, (calls, told, wrong) = p.known[w], p.does[w]
                    k = [when(k.collects), {n: (self.loose(at), what, when(x)) for n, (at, what, x) in k.needs.items()}, *(getattr(k, x) for x in FIELDS[2:])]
                    ways[w] = (sums(w), sorted(group), k, calls, [((self.loose(a), about, older, *(when(y) if type(y) is tuple else y for y in more_)), (self.loose(at), relocated(what, self.loose), when(x), *more)) for (a, about, older, *more_), (at, what, x, *more) in told.items()],
                               [(self.loose(at), x) for at, x in wrong])
        return led, ways


FIELDS = "collects", "needs", "uses", "loses", "fails", "into", "gives", "outs", "puts", "far", "when", "whence", "writes", "wrote", "left", "odd", "drops", "order", "rests", "ends", "reads"


def once_more(path):
    """As `found`, but only what a change can have touched is looked at again: see kept.py, which does the same for C."""
    from holds import Holds, part
    g, place = opened(path), place_of(path, "holds")
    was, led, ways, all_, copies = before(place) or ({}, {}, {}, None, {})
    g.knew(copies)
    parts = {n: was[n] if n in was and was[n][0] == s.hash else (s.hash, part(g.decls.full(n), g.claimed.get(n, ()))) for n, s in g.slices.items()}
    old = Before(g, led, ways)
    p = Holds(g, {n: x for n, (_, x) in parts.items()}, old)
    if (now := (p.holders, p.undo, p.marks, p.cages, p.views, p.tops)) != all_:
        old.of, old.ways = {}, {}
    p.run()
    out = lines(p)
    led, ways = old.now(p)
    all_ = FORM, compiler_hash(), (parts, led, ways, now, still(g, [x[0] for x in (*led.values(), *ways.values())]))
    try:
        got = marshal.dumps(all_)
    except ValueError:
        got = marshal.dumps(bare(all_))
    keep(place, zlib.compress(got, 1))
    return out


def bare(x):
    """The same with plain words only. Some names in a tree are of a kind of their own, which `marshal` doesn't know."""
    if isinstance(x, dict):
        return {bare(k): bare(v) for k, v in x.items()}
    return str(x) if isinstance(x, str) else type(x)(map(bare, x)) if type(x) in (tuple, list, set, frozenset) else x


ONCE = "\0"                                                 # behind this stands what one line of a file says for all that follow: what it is about, and the text


def once(what, text):
    return f"{ONCE}{what}{ONCE}{text}{ONCE}"


def lines(p):
    """What is wrong, a line for each. Advice, and what in C a function leads to, stands only in the first one of a file that needs it."""
    g = p.g
    out, all_, hang = [], sorted(set(told(p))), {}
    for _, (_, what, when, *_) in p.told.items():
        if isinstance(what, tuple):
            what = what[0]
        for n in {x for f in ([when[1]] if when else [what.split(" ")[0]]) for x in in_c(p, f)[1][:MOST]}:
            hang[n] = hang.get(n, 0) + 1
    if len(all_) > MOST and hang:                           # one word there can be worth hundreds here
        asked, home = {g.first[at >> 16] for at, _ in all_}, {n: g.first[g.at_of(n) >> 16] for n in hang}
        first = sorted(hang, key=lambda n: (home[n] not in asked, -hang[n], n))         # those of a file that has nothing to mend come last
        by = {}
        for n in first[:MANY_IN_C]:
            by.setdefault("" if home[n] in asked else f"in {g.files[home[n]]} ", []).append(f"{said(n)} {hang[n]}")
        out.append(f"{g.where(g.at_of(first[0]))}: {len(all_)} places may need something held, and most of that can hang on what C does. Nobody has said of these if they can collect, and so many places ask: "
                   f"{'; '.join(x + ', '.join(ns) for x, ns in by.items())}{f' and {len(first) - MANY_IN_C} more' if len(first) > MANY_IN_C else ''}. Look there first, and put `: quiet` behind the line of each that never does")
    for first in dict.fromkeys(g.first[at >> 16] for at, _ in all_):
        mine = [(at, text) for at, text in all_ if g.first[at >> 16] == first]
        there = set()
        for at, text in mine[:MOST]:
            parts = text.split(ONCE)
            text = "".join(x if i % 3 == 0 else x * (parts[i - 1] not in there) if i % 3 == 2 else "" for i, x in enumerate(parts))
            there.update(parts[1::3])
            out.append(f"{g.where(at)}: {said(text)}")
        if len(mine) > MOST:
            out.append(f"{g.files[first]}: and {len(mine) - MOST} more like these")
    return out


# What to say.
def line(p, at, here):
    """Which line this is, for somebody who looks at `here`."""
    g = p.g
    return f"line {line_in(g, at)}" + f" of {g.files[at >> 16]}" * (g.first[at >> 16] != g.first[here >> 16])


def named(p, about, at, name, here):
    """What the author calls this."""
    about = "what this loop goes through" if about[0] == " " else about.rstrip(" .*+-,'~")
    if name or re.fullmatch(r"[a-z_]\w*", about) and about not in p.g.decls:
        return f"`{name or about}`"
    return f"`{about}` of {line(p, at, here)}" if re.search(r"\W", about) and " " not in about else f"what comes from {said(about)} in {line(p, at, here)}"


def marker(p, holder):
    """With which function its callers mark a reference before it is held."""
    g, seen, full = p.g, {}, getattr(p.g.decls, "full", p.g.decls.__getitem__)
    for n, part in p.parts.items():
        for c in nodes(full(n)) if part[1] in ("fn", "pub") else ():
            for a in c[3] if c[0] == "call" and c[2][-1] in (holder, holder.removeprefix(g.stems.get(holder, ""))) else ():
                if a[0] == "call" and a[2][0] == "name" and len(a[3]) == 1:
                    seen[a[2][2]] = seen.get(a[2][2], 0) + 1
    good = [f for f in seen if (d := plainly(g.decls.get(f, " ")))[0] == "fn" and [t for _, _, t in d[3]] == ["u32"] and d[4] == "u64"]
    return min(good, key=lambda f: (-seen[f], f), default=None)


def field(p, name, t):
    """`s.circ`, where `s` is of this type, or `s.circ of show`: a part of which record that is, and what it is called there. Whoever says there that it is a number says so for all."""
    if not (m := re.fullmatch(r"([a-z_]\w*)((?:\.\w+|\[[^\]]*\])+)(?: of (\S+))?", name.rstrip(" .*+-,'~"))):
        return None
    from traces import steps
    g, out = p.g, None
    if m[3]:
        d = next((d for n in p.place if said(n) == m[3] and (d := plainly(g.decls[n]))), " ")
        t = next((p.type(t) for _, n, t in d[3] if n == m[1]), None) if len(d) > 3 else None
    for step in steps(m[2]):
        d = g.decls.get(t[1], " ") if isinstance(t, tuple) and t[0] == "struct" else " "
        if step[0] == "[":
            t = t[1] if isinstance(t, tuple) and t[0] in ("list", "loan", "array", "vec") else None
        elif d[0] == "struct":
            out, t = (t[1], step[1:]), next((p.type(x) for n, _, x in d[3] if n == step[1:]), None)
        else:
            return None
    return out


def listing(names, how="and"):
    """a, b and c"""
    return f"{', '.join(names[:-1])} {how} {names[-1]}" if len(names) > 1 else "".join(names)


class Advice:
    """What to do about something that nobody holds."""

    def __init__(self, p):
        self.p, self.holder = p, min(p.holders, key=lambda n: (len(p.holders[n]), n), default="hold")
        self.d, self.mark = p.g.decls.get(self.holder, " "), None

    def how(self, x, kind, fn):
        """The block that holds it, in words that can stand there."""
        p, d = self.p, self.d
        its = next((n for _, n, t in plainly(p.g.decls.get(fn, " "))[3] if p.type(t) in p.roots), None) if fn in p.parts else None
        takes = next((t for _, n, t in d[3] if n in p.holders.get(self.holder, ())), None)
        if kind == "u32" and takes == "u64":
            self.mark = self.mark or (marker(p, self.holder),)
            x = f"{self.mark[0]}({x})" if self.mark[0] else "…"
        return f"`with {its or d[3][0][1]}.{self.holder.removeprefix(p.g.stems.get(self.holder, ''))}({x}):`" + " with its mark as a reference" * (x == "…" and kind == "u32")

    def say(self, x, kind, fn, field=None):
        if field:                                           # its record can say it once
            at = next(at for n, at, _ in self.p.g.decls[field[0]][3] if n == field[1])
            return (f"Hold it before that, {self.how(x, kind if kind != 'list' else None, fn)}, or say who does, `{x} held by …`{ONCE}"
                    + once("plain field", f". If it is a number, `plain {field[1]}` in `{said(field[0])}` says so, {line(self.p, at, at)} of {self.p.g.files[at >> 16]}")[:-1])
        if kind == "list":
            return f"Hold each of its elements before that, {self.how('…', None, fn)}, or say who does, `{x} held by …`. If all of them are numbers, `plain {x}` where it gets its name says so"
        if kind and kind[:3] == "or ":
            return f"First `let x = {x} else: …` takes out what it gives. Then hold that, {self.how('x', kind[3:], fn)}, or say who does, `… held by …`"
        return f"Hold it before that, {self.how(x, kind, fn)}, or say who does, `{x} held by …`. If it is a number, `plain {x}` where it gets its name says so"


def in_c(p, whom):
    """What in C this one leads to that may collect: the one that was met first, and all of which nobody has said if they do."""
    memo = p.memo.setdefault("in C", {})
    if whom not in memo:
        seen, n = set(), whom
        while n not in seen and p.collects(n):
            seen.add(n)
            n = p.collects(n)[1]
        first, seen, todo = n if p.g.decls.get(n, " ")[0] == "extern" else None, {whom}, [whom]
        while todo:
            more = p.leads(todo.pop(), ("fn", "pub", "extern")) - seen - p.quiet
            seen |= more
            todo += more
        memo[whom] = first, sorted(x for x in seen | {first} - {None} if p.g.decls.get(x, " ")[0] == "extern" and not p.parts[x][2])
    return memo[whom]


def runs(p, whom):
    """That this one may collect, and why: what in C it leads to, and what to say if that never does."""
    (first, open_), it = in_c(p, whom), f"{whom} may collect"
    why = f", as it leads to {first} in C" + f" and to {len(open_) - 1} more there" * (first in open_ and len(open_) > 1) if first and first != whom else ""
    if first in open_:
        why += f". If {f'none of them ever does that, `: quiet` behind their lines says so' if len(open_) > 1 else f'{first} never does that, `: quiet` behind its line says so'}"
    return it + (why and once(f"runs {whom}", why))


def needs(p, what):
    """Who has to have it held, and what to say if that is in C."""
    f = what.split(" ")[0]
    if p.g.decls.get(f, " ")[0] == "extern" and not p.parts[f][2]:
        return what + once(f"runs {f}", ". If it never collects, `: quiet` behind its line says so, `: holds …` that it holds something itself, and `: takes …` that it does so until it has used it")
    return what if "may collect" in what else f"{what}, and may collect"


def needed_at(p, what):
    """The source of an obligation, without replacing the failing use or its advice."""
    text = ""
    seen = set()
    # @ref LLP 0068.036.002#trial — retain the obligation's origin, not a guessed causal edit
    obligation = re.compile(r"(\S+) needs (\S+) while it runs")
    for _ in range(4):
        m = obligation.fullmatch(what)
        if not m or tuple(m.groups()) in seen:
            break
        seen.add(tuple(m.groups()))
        # Display names can collide after specialization. Omit an ambiguous source.
        choices = [n for n in p.parts if said(n) == m[1]]
        if len(choices) != 1:
            break
        n = choices[0]
        k = p.known.get((n, ()))
        if not k or m[2] not in k.needs:
            break
        at, what, when = k.needs[m[2]]
        # A conservative method lookup can join same-named callees. The first
        # obligation recorded in that join cannot identify a unique target.
        if nested := obligation.fullmatch(what):
            leaf = nested[1].rsplit(".", 1)[-1]
            if sum(said(name).rsplit(".", 1)[-1] == leaf for name in p.parts) > 1:
                text += f". Needed at {p.g.where(at)}: more than one declaration of {leaf}"
                break
        text += f". Needed at {p.g.where(at)}: {what}"
        if when:
            text += f", after {when[1]} may collect at {p.g.where(when[0])}"
    return text


def told(p):
    """The place of each mistake, and what to say about it."""
    g, advice, parts, same, when_ = p.g, Advice(p), {}, {}, {}
    library = {i for i, f in enumerate(g.files) if str(f).startswith("std/")}
    for (made, about, older, *_), (at, what, when, fn, name, kind, *t) in p.told.items():
        if about == "*cast" and not marker(p, advice.holder):       # nobody here gives a reference a mark
            continue
        if about[0] == "*":
            yield at, what
            continue
        ended = ""
        if isinstance(what, tuple):
            what, origin, site, owners = what
            fact = f"`held by {', '.join(owners)}`" if owners else "owner fact"
            ended = f". The earlier {fact} at {g.where(origin)} may be invalidated by a write at {g.where(site)}"
        who, old = named(p, about, made, name, at), " of an earlier turn" * older
        x = who[1:-1] if who[0] == who[-1] == "`" and not re.search(r"\.[A-Z]", who) else "…"      # in a sum there is no way to a part but a `match`
        if (its := field(p, name or about, *t)) and g.decls[its[0]][1] >> 16 in library:      # nobody writes anything there
            its, x = None, re.split(r"[.[]", x)[0]
        way = "field" if its else "or" if kind and kind[:3] == "or " else kind == "list"
        say = once(f"hold {way}", ". " + advice.say(x, kind, fn, its))
        say += needed_at(p, what) + ended
        if its:
            declaration = next(a for n, a, _ in g.decls[its[0]][3] if n == its[1])
            say += f". {who} is a field `{its[1]}` of `{said(its[0])}`, {g.where(declaration)}"
        source = about.rstrip(" .*+-,'~")
        if name and source in g.decls and plainly(g.decls[source])[0] in ("fn", "pub"):
            say += f". `{name}` comes from {said(source)} at {g.where(made)}; {said(source)} is declared at {g.where(g.decls[source][1])}"
        if when:
            one = when_.setdefault((at, who, what), [its, say, [], True])
            one[:2] = max((one[1], one[0] or ()), (say, its or ()), key=lambda x: (len(x[0]), x))[::-1]      # one place can come from several, and the walk meets them in any order
            one[2].append(when)
            one[3] &= older
            continue
        elif its:
            text = f"nobody holds {who}{old} here: {needs(p, what)}{say}"
        else:
            same.setdefault((at, needs(p, what)), []).append((who + old, say))
            continue
        if its:
            parts.setdefault(its, []).append((at, text))
        else:
            yield at, text
    for (at, who, what), (its, say, whens, older) in when_.items():       # one for each place, however many calls before it may collect
        (first, whom), *more = sorted(set(whens))
        lines_, names = [str(line_in(g, x)) for x in dict.fromkeys(x for x, _ in more) if x != first], [x for x in dict.fromkeys(x for _, x in more) if x != whom]
        lines_ = lines_ if len(lines_) < 5 else [*lines_[:3], f"{len(lines_) - 3} more lines"]
        text = f"{who}{' of an earlier turn' * older} is {what}, and nobody held it in {line(p, first, at)}{', or in ' * bool(lines_)}{listing(lines_)}, where {runs(p, whom)}"
        text += f"{', and so may ' * bool(names)}{listing(names)}{say}"
        if its:
            parts.setdefault(its, []).append((at, text))
        else:
            yield at, text
    for (at, why), all_ in same.items():                    # one for each call that needs them
        yield at, f"nobody holds {listing(sorted({who for who, _ in all_}), 'or')} here: {why}{min(all_)[1]}"
    for (record, f), all_ in parts.items():                 # one for each field, however many use it
        there = next(at for n, at, _ in g.decls[record][3] if n == f)
        if len(all_) == 1:
            yield all_[0]
        else:
            at, text = min(all_)
            text = re.sub(f"{ONCE}plain field{ONCE}[^{ONCE}]*{ONCE}", "", text)
            yield there, (f"`{f}` of `{said(record)}` is needed in {len(all_)} places after something that may collect, and nobody holds it{once('many', f'. If it is a number, `plain {f}` here says so for all of them')}. "
                          f"The first is {line(p, at, there)}{f' of {g.files[at >> 16]}' if g.first[at >> 16] == g.first[there >> 16] else ''}: {text}")
    doors = {}
    for n, k in ((n, k) for (n, way), k in p.known.items() if not way):
        d = g.decls.get(n, " ")
        first = g.first[d[1] >> 16] if d[0] == "pub" else None
        held = {x for what, x in p.parts[n][2] if what == "held"}
        if held and d[0] != "pub":
            yield d[1], f"{said(n)} says that C holds {min(held)}, but only S calls it, and sees by itself who holds that. `held` is for a `pub fn`"
        if d[0] == "pub" and first not in p.elsewhere:
            for x, how_ in k.needs.items():
                if (x := re.split(r"[.[]", x)[0]) not in p.by_c.get(first, {}) and x not in held:
                    doors.setdefault((first, x), []).append((d[1], n, *how_))
    calls = {}
    for (first, x), all_ in doors.items():                  # one for each name, however many functions there are, and one for all names that the same functions need
        calls.setdefault((first, tuple(sorted(x[:2] for x in all_))), []).append((min(all_)[2:], x))
    for (first, all_), names in calls.items():
        (at, n), ((there, what, when), x) = all_[0], min(names, key=lambda x: (x[0][0], x[1]))
        names, them = [x, *sorted(y for _, y in names if y != x)], "them" if len(names) > 1 else "it"
        why = f"{x} is {what}, and before that, in {line(p, when[0], at)}, {runs(p, when[1])}" if when else needs(p, what)
        more = f", and so do{f' {len(all_) - 1} more functions' if len(all_) > 2 else 'es another one'} here" if len(all_) > 1 else ""
        yield at, (f"C hands {listing([f'`{y}`' for y in names])} to {n}, which needs {them} as long as it runs{more}. See {line(p, there, at)}: {why}"
                   + once("door", f". If C holds {them} that long, `held {', '.join(names)}` as the first line of the function says so, or at the top of the file for each `pub fn` in here that is given an `{x}`. If "
                          f"it is a number or an address, `plain {x}` where the function is given it. If neither is so, hold it in here first, {advice.how(x, p.type(next((t for _, m, t in g.decls[n][3] if m == x), None)), n)}") + needed_at(p, what))
    for first, names in p.by_c.items():
        for x, at in names.items():
            if not any(x in part[5] and g.first[g.at_of(n) >> 16] == first for n, part in p.parts.items()):
                yield at, f"no `pub fn` in this file is given anything called {x}"
    yield from p.wrong


SAYS = {"by": "Something else is said to hold these", "quiet": "These are said not to collect", "holds": "These are said to hold what C is given", "takes": "These are said to hold it only until C has used it", "plain": "These are said to be numbers", "held": "C is said to hold these"}


def listed(path):
    """All that authors say about who holds what, as nobody checks that."""
    g = Program(path)
    if g.errors:
        return False
    lines = {}
    for n, claims in g.claimed.items():
        d = g.decls.get(n, " ")
        for c in claims:
            if c[0] != "holds" or d[0] == "extern":
                lines.setdefault(c[0], set()).add(c[1])
    for ds in g.keepers.values():
        lines.setdefault("held", set()).update(d[1] for d in ds)
    for kind, title in SAYS.items():
        if lines.get(kind):
            print(f"{title}:")
            for at in sorted(lines[kind]):
                print(f"  {g.where(at)}: {g.texts[at >> 16].splitlines()[line_in(g, at) - 1].strip()}")
    if not lines:
        print("nothing is said here about who holds what")
    sys.stdout.flush()                                      # in a large program the rest takes a minute or more
    with suppress(NotKept, Wrong):
        if words := needless(path):
            print("Without these words the same is said, so all of them can go. Nobody would notice if one of them was wrong:")
            for at, word in sorted(words):
                print(f"  {g.where(at)}: `{word}` in {g.texts[at >> 16].splitlines()[line_in(g, at) - 1].strip()}")
    return True


class Left(Before):
    """For a run in which these declarations have fewer words than in the run `last`. Only who has asked for one of them is looked at again, and who calls somebody of whom something else is known now."""

    def __init__(self, last, fewer):
        super().__init__(last.g, ways=last.known)
        self.last, self.fewer = last, fewer

    def leads(self, n):
        return self.last.leads_to.get(n)

    def still(self, p, group):
        q = self.last
        ways = [w for n in group for w in self.of[n] if w in q.does]
        if any(w[0] in self.fewer or w not in q.old.asked or q.old.asked[w].odd or not self.fewer.isdisjoint(q.old.asked[w].names) for w in ways):
            return False
        others = {c for w in ways for c in q.does[w][0] if c[0] not in group}
        p.solve(sorted(c for c in others if c not in p.known))
        if any(p.known[c] is not q.known[c] and p.known[c].key() != q.known[c].key() for c in others):
            return False
        for w in ways:
            p.known[w], p.does[w], self.asked[w] = q.known[w], q.does[w], q.old.asked[w]
        return True


class Needed(Exception):
    """Without that word something more is said."""


ORDER = "by", "plain", "held", "takes", "holds", "quiet"     # of two words that say the same, the one for a single line goes first


def needless(path):
    """The words that answer no question, with their places. Each is left out alone, and then all of those together, as two of them can be there for the same thing."""
    from holds import Holds, part

    class Fewer(Holds):
        def solve(self, ways):
            super().solve(ways)
            if any(not self.does[w][1].keys() <= self.old.last.does.get(w, ((), {}))[1].keys() for w in ways if not w[1]):
                raise Needed
    g = opened(path)
    p = Holds(g, {n: part(g.decls.full(n), g.claimed.get(n, ())) for n in g.slices}, Before(g))
    p.run()
    if not p.holders:
        return []
    before_ = set(told(p))

    def without(p, some):
        """The same without these words, or None if more is said then."""
        was, fewer = dict(g.claimed), {n for _, n, _ in some if n in g.claimed}
        g.claimed.update((n, [c for c in g.claimed[n] if not any(c is x for *_, x in some)]) for n in fewer)
        with suppress(Wrong, Needed):
            q = Fewer(g, {**p.parts, **{n: part(g.decls.full(n), g.claimed[n]) for n in fewer}}, Left(p, fewer))
            q.by_c = {first: {x: at for x, at in names.items() if (at, first, x) not in some} for first, names in p.by_c.items()}
            q.run()
            if set(told(q)) <= before_:
                return q
        g.claimed.clear()
        g.claimed.update(was)

    def most(p, some):
        """As many of them as can go."""
        if q := without(p, some):
            return q, some
        if len(some) < 2:
            return p, []
        p, first = most(p, some[:len(some) // 2])
        p, then = most(p, some[len(some) // 2:])
        return p, first + then
    local = lambda n, c: p.parts[n][1] in ("fn", "pub") and (*c, None)[2] not in [x for _, x, _ in plainly(g.decls.full(n))[3]]
    words = [((ORDER.index(c[0]) + 9 * (not local(n, c)), c[1]), (c[1], n, c)) for n, cs in g.claimed.items() for c in cs if n in p.parts and not (c[0] == "holds" and p.parts[n][1] in ("fn", "pub"))]
    words += [((99, at), (at, first, x)) for first, names in p.by_c.items() if first not in p.elsewhere for x, at in names.items()]     # those at the top of a file, for all of its doors
    words = [w for _, w in sorted(words, key=lambda w: w[0])]
    alone = tried(len(words), lambda i: without(p, [words[i]]))
    _, out = most(p, [words[i] for i in alone])
    of = lambda e: said(e) or "…" if isinstance(e, str) else f"{said(e[2][-1])}(…)" if e and e[0] == "call" and isinstance(e[2][-1], str) else "…" if (x := shown(e or " ")) == "this" else x
    return [(at, f"held {c}" if isinstance(c, str) else f"{of(c[2])} held by {', '.join(c[3])}" if c[0] == "by" else " ".join(x for x in c[:1] + c[2:3] if x)) for at, _, c in out]
