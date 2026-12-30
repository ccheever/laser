"""What a program is missing for its open checks to close: `laser.py facts FILE [--write]`. LLP 0068.038.000.

It begins where a place in a list is open. It follows the number back to where it comes from: through names, calls, results, records and loops. Wherever something would have to hold for the
place to be there, it writes that down as a line, `needs`, `gives`, `keep` or `each`. Then the prover is asked about the program with all of these lines, and those that it can't show go out
again, until all that are left are shown. So nothing here has to be right. A wrong guess takes time, and it can't make anything look shown: what comes out are lines like those that somebody
types, and `stops` asks about them from then on.

Most of these ways end where a number comes in that nobody vouches for: out of a text, or from whoever calls a `pub` function. No fact can hold there, but one check can, and then all the lines
behind it hold too. So it finds these places, and says which check it would take and how many others stand on it."""
import re
import shutil
import sys
import tempfile
import time
from collections import defaultdict, namedtuple
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import disk
import stops
from generic import STD
from laws import look_at_all
from names import ASSERT, EACH, GIVES, INDEX, KEEP, MEMORY, NEEDS
from program import listed, word
from syntax import Wrong, nodes

ANY = "*"                                                   # some element of a list, on the way to a place
FACTS = ("needs", "gives", "keep", "fails", "each", "undone")
MOST, DOORS, FEW, TURNS = 400, 12, 2, 6                     # lines that are guessed for one program, checks that are proposed, places that one of them has to help, and how often it looks for more
WIDE = 120                                                  # letters in a line
LONGER = 2                                                  # so many times as long as everything before it may take what leaves out lines
Line = namedtuple("Line", "kind owner at text")             # `at` is what it belongs to: a function, a loop or a record


class Reader:
    """Who calls whom, and where each number comes from, as far as one can read it in the program."""

    def __init__(self, g):
        self.g = g
        self.fns = {d[2]: d for d in g.fns("fn", "pub")}
        self.params = {n: {p: (mode, t) for mode, p, t in g.params(d)} for n, d in self.fns.items()}
        self.own = {n for n, d in self.fns.items() if self.ours(d[1])}
        self.uses, self.sets, self.gives, self.loops = defaultdict(list), defaultdict(list), defaultdict(list), defaultdict(list)
        self.calls, self.moves, self.seen = defaultdict(list), defaultdict(list), []
        for n, d in self.fns.items():
            self.walk(n, d[5], dict.fromkeys(self.params[n], ("param",)), ())
        for n, at, e, env, loops, first in self.seen:
            name, args = self.callee(n, e, env)
            if name:
                self.calls[name].append((n, at, args, env, first))
            elif e[2][0] == "dot":
                self.moves[e[2][3]].append((n, at, [e[2][2], *map(bare, e[3])], env, loops))
        given = {x[2] for d in g.decls.values() if len(d) > 5 for c in nodes(d[5]) if c[0] == "call" for x in c[3] if isinstance(x, tuple) and x[0] == "name"}
        self.handed = given & self.fns.keys()               # who is handed on as a value may be called with anything

    def ours(self, at):
        """Is this in a file of the program, in its folder or below, and not in one of the library?"""
        f = Path(self.path_of(at)).resolve()
        return bool(self.g.files[at >> 16]) and STD not in f.parents and self.g.path.resolve().parent in f.parents and f.exists()

    def path_of(self, at):
        f = Path(self.g.files[at >> 16])
        return f if f.is_absolute() else self.g.path.resolve().parent / f

    # What stands where.
    def walk(self, n, stmts, env, loops):
        for s in stmts:
            k = s[0]
            self.first = s[1] if k in ("do", "let", "var", "set", "return", "place", "if", "match") else 0
            if k in FACTS:
                continue
            if k == "several":
                self.walk(n, s[1], env, loops)
                continue
            if k == "match":
                self.look(n, s[2], env, loops)
                for cases, body in s[3]:
                    self.walk(n, body, {**env, **{p: ("part",) for c in cases if c[0] == "case" for p in c[3] if isinstance(p, str)}}, loops)
                continue
            if k in ("while", "for"):
                self.loops[n].append((s, dict(env)))
                for e in s[2:-1]:
                    self.look(n, e, env, loops if k == "for" else (*loops, s[1]))
                self.walk(n, s[-1], {**env, **({s[2]: ("turn",)} if k == "for" else {})}, (*loops, s[1]))
                continue
            for x in s[1:]:
                if isinstance(x, list) and k in ("if", "change", "with", "open"):
                    self.walk(n, [y for y in x if isinstance(y, tuple)], dict(env), loops)
                else:
                    self.look(n, x, env, loops)
            if k in ("let", "var"):
                env[s[2]] = (k, s[4], dict(env), s[1], s[3])
            elif k == "place":
                env[s[3]] = ("place", s[4], dict(env))
            elif k == "open":
                env.update({p: ("part",) for p in s[4] if isinstance(p, str)})
            elif k == "set":
                self.sets[n].append((s, dict(env), loops))
            elif k == "return" and s[2] is not None:
                self.gives[n].append((s[2], dict(env), s[1]))

    def look(self, n, e, env, loops):
        perhaps = {id(y) for x in nodes(e) if x[0] == "pick" or x[0] == "bin" and x[2] in ("and", "or", "&&", "||") for y in nodes(x)}
        for x in nodes(e):
            if x[0] == "at":
                self.uses[n].append((x, dict(env), loops))
            elif x[0] == "call":
                self.seen.append((n, x[1], x, dict(env), loops, self.first if id(x) not in perhaps else 0))

    def callee(self, n, e, env):
        """The function that this calls, and what it is handed. None if it is something of the language."""
        f, args = e[2], [bare(a) for a in e[3]]
        if f[0] == "name":
            return (f[2], args) if f[2] in self.fns and len(args) == len(self.params[f[2]]) else (None, args)
        if f[0] != "dot":
            return None, args
        args = [f[2], *args]
        ts = {repr(self.type_at(n, r, w)) for r, w in self.paths(n, f[2], env)}
        fit = [m for m in self.fns if (m == f[3] or m.endswith("_" + f[3])) and len(self.params[m]) == len(args) and repr(next(iter(self.params[m].values()))[1]) in ts]
        return (fit[0] if len(fit) == 1 else None), args

    # Where a number comes from.
    def paths(self, n, e, env, deep=0):
        """The places that this can be: a parameter, or a variable with a $ in front, and the steps from there."""
        if deep > 12:
            return []
        if e[0] == "name":
            w = env.get(e[2])
            if w is None or w[0] in ("turn", "part"):
                return []
            if w[0] == "param":
                return [(e[2], ())]
            if w[0] == "place" or w[0] == "let" and w[1] and w[1][0] in ("name", "dot", "at", "pick"):
                return self.paths(n, w[1], w[2], deep + 1)
            return [("$" + e[2], ())]
        if e[0] == "dot":
            return [(r, (*w, e[3])) for r, w in self.paths(n, e[2], env, deep + 1)]
        if e[0] == "at":
            return [(r, (*w, ANY)) for r, w in self.paths(n, e[2], env, deep + 1)]
        if e[0] == "pick":
            return [p for x in e[3:5] for p in self.paths(n, x, env, deep + 1)]
        return self.paths(n, e[2], env, deep + 1) if e[0] == "edit" else []

    def origins(self, n, e, env, steps=(), deep=0):
        """What this number can be: ("path", root, steps), ("num", k), ("len", root, steps), ("call", name, args, env, steps), or ("?",) if nobody can read it."""
        on = lambda x, env=env, steps=steps: self.origins(n, x, env, steps, deep + 1)
        if e is None or deep > 12:
            return [("?",)]
        k = e[0]
        if k == "num":
            return [("num", e[2])]
        if k == "name":
            w = env.get(e[2])
            if w is None:
                c = self.g.const(e)
                return [("num", c)] if isinstance(c, int) else [("?",)]
            if w[0] == "param":
                return [("path", e[2], steps)]
            if w[0] == "place":
                return on(w[1], w[2])
            if w[0] == "let":
                return on(w[1], w[2])
            if w[0] == "var":
                out = on(w[1], w[2]) if w[1] is not None else [("num", 0)]
                for s, there, _ in self.sets[n]:
                    root, way = s[2], ()
                    while root[0] == "dot":
                        root, way = root[2], (root[3], *way)
                    if root[0] == "name" and root[2] == e[2] and there.get(e[2], " ")[3:4] == w[3:4] and way == steps[:len(way)]:
                        out = out + (on(s[4], there, steps[len(way):]) if s[3] == "=" else [("?",)])
                return out + [("path", "$" + e[2], steps)] * bool(steps)        # a record of its own can also be what somebody else has changed
            return [("?",)]
        if k == "dot":
            if e[3] == "len" and not steps:
                return [("len", *p) for p in self.paths(n, e[2], env)] or [("?",)]
            return on(e[2], steps=(e[3], *steps))
        if k == "at":
            return on(e[2], steps=(ANY, *steps))
        if k == "pick":
            return on(e[3]) + on(e[4])
        if k == "try":
            return on(e[2])
        if k == "make" and steps:
            return next((on(v, steps=steps[1:]) for f, v in e[3] if f == steps[0]), [("num", 0)])
        if k == "call":
            name, args = self.callee(n, e, env)
            if name:
                return [("call", name, args, env, steps)]
            f = e[2][2] if e[2][0] == "name" else None
            if word(f) and len(args) == 1:
                return on(args[0])
            if f in ("min", "max") and len(args) == 2:
                return on(args[0]) + on(args[1])
            if f and not args and self.g.decls.get(f, " ")[0] == "struct":
                return [("num", 0)]
        return [("?",)]

    def type_at(self, n, root, steps):
        t = self.params[n].get(root, (0, None))[1] if root[0] != "$" else self.type_of_variable(n, root[1:])
        for s in steps:
            if not isinstance(t, tuple):
                return None
            t = (t[1] if t[0] in ("list", "loan", "array") else None) if s == ANY else dict(self.g.fields(t)).get(s) if t[0] == "struct" else None
        return t

    def type_of_variable(self, n, x):
        for s in nodes(self.fns[n][5]):
            if s[0] in ("let", "var") and s[2] == x:
                e, t = s[4], s[3]
                try:
                    if t is not None:
                        return self.g.type(t, s[1])
                    e = e[2] if e and e[0] == "try" else e
                    if e and e[0] == "call" and e[2][0] == "name":
                        t = self.fns[e[2][2]][4] if e[2][2] in self.fns else e[2][2] if self.g.decls.get(e[2][2], " ")[0] == "struct" else None
                        t = self.g.type(t, s[1])
                        return t[1] if isinstance(t, tuple) and t[0] == "or" else t
                    return self.g.type(e[2], s[1]) if e and e[0] == "make" and isinstance(e[2], str) else None
                except Wrong:
                    return None
        return None


def bare(a):
    return a[2] if a[0] in ("edit", "shared") else a


def shown(root, steps):
    return ".".join([root.lstrip("$"), *steps])


def source(e):
    """How one would write this, or None if it does more than to say where something is."""
    if e[0] == "name":
        return e[2] if isinstance(e[2], str) and e[2][:1] not in " $" else None
    if e[0] == "num":
        return str(e[2])
    if e[0] in ("dot", "at"):
        a, b = source(e[2]), e[3] if e[0] == "dot" else source(e[3])
        return a and b and (f"{a}.{b}" if e[0] == "dot" else f"{a}[{b}]")
    return None


def less(left, xs):
    """This number leads into this list."""
    return f"{xs}.len > {left}" if left.isdigit() else f"{left} < {xs}.len"


class Guesser(Reader):
    """What would have to hold for each number to lead into its list. `why` says for each line which check or line wanted it, and `enters` which check at the beginning of a `pub` function did."""

    def __init__(self, g):
        super().__init__(g)
        self.why, self.enters, self.asked, self.says, self.helps = defaultdict(set), defaultdict(set), set(), {}, defaultdict(set)

    def line(self, kind, owner, at, text, parent, n):
        """One more line that could be missing. It helps in the function `n`, and who calls the owner hears what that gives."""
        x = Line(kind, owner, at, text)
        new = x not in self.why
        if new and len(self.why) >= MOST:
            return x, False
        self.why[x].add(parent)
        self.helps[x] |= {n} if kind != "gives" else {m for m, *_ in self.calls[owner]}
        return x, new

    def at_call(self, x, n, at):
        """What one would check before this call so that this line holds there: where the statement begins, and the text."""
        if x not in self.says:                              # it speaks of all elements
            return None
        (left, xs), names = self.says[x], list(self.params[x.owner])
        for m, there, args, env, first in self.calls[x.owner]:
            if m == n and there == at and first and n in self.own:
                on = lambda root, steps: (a := source(args[names.index(root)])) and ".".join([a, *steps])
                a, b = str(left[1]) if left[0] == "num" else on(*left[1:]), on(*xs)
                if a and b:
                    return first, less(a, b)
        return None

    def fits(self, n, left, xs):
        """A number that isn't negative by its type, and something that has a length."""
        t, u = self.type_at(n, *xs), self.type_at(n, *left[1:]) if left[0] == "path" else "u32"
        return ANY not in xs[1] and isinstance(t, tuple) and t[0] in ("list", "loan") and word(u) and u[0] == "u"

    def want(self, n, lefts, lists, parent, at):
        """Somebody needs each of these numbers to be less than each of these lengths, in this function."""
        for left in lefts:
            for xs in lists:
                key = n, repr(left)[:600], xs, parent
                if key in self.asked:
                    continue
                self.asked.add(key)
                if left[0] == "call":
                    self.result(n, left, xs, parent, at)
                elif left[0] == "num" and left[1] >= 1 << 16:
                    pass                                    # it stands for `none`, and who reads it has looked
                elif left[0] in ("num", "path") and not (left[0] == "path" and ANY in left[2]):
                    self.need(n, left, xs, parent, at)
                elif left[0] == "path":
                    self.every(n, left, xs, parent, at)

    def need(self, n, left, xs, parent, at):
        """A number and a list that this function has under names."""
        if not self.fits(n, left, xs):
            return
        text = f"{shown(*left[1:])} < {shown(*xs)}.len" if left[0] == "path" else f"{shown(*xs)}.len > {left[1]}"
        roots = {xs[0], *left[1:2 * (left[0] == "path")]}
        self.keep(n, roots, text, parent)
        if any(r[0] == "$" for r in roots):
            return self.made(n, left, xs, parent, at)
        d = self.fns[n]
        if n not in self.own or not self.calls[n] or d[0] == "pub" or n in self.handed:
            if n in self.own and (first := next((s[1] for s in d[5] if s[0] not in FACTS), 0)):
                self.enters[first, text].add(parent)
            return
        x, new = self.line("needs", n, d[1], text, parent, n)
        if not new:
            return
        self.says[x] = left, xs
        names = list(self.params[n])
        for m, there, args, env, _ in self.calls[n]:
            lists = [(r, (*w, *xs[1])) for r, w in self.paths(m, args[names.index(xs[0])], env)]
            self.want(m, [left] if left[0] == "num" else self.origins(m, args[names.index(left[1])], env, left[2]), lists, x, there)
        if left[0] == "num" or left[1] == xs[0]:
            self.stays(n, left, xs, x)

    def keep(self, n, roots, text, parent):
        """What a loop may change, it has to say, unless the prover finds that out by itself."""
        for s, env in self.loops[n] if n in self.own else ():
            if all(env.get(r.lstrip("$"), " ")[0] in ("param", "var") for r in roots) and roots & {r for r in self.touched(n, s)}:
                self.line("keep", n, s[1], text, parent, n)

    def touched(self, n, s):
        for x in nodes(s[-1]):
            e = x[2] if x[0] in ("set", "edit") else x[2][2] if x[0] == "call" and x[2][0] == "dot" else None
            while e and e[0] in ("dot", "at", "cut"):
                e = e[2]
            if e and e[0] == "name":
                yield e[2] if e[2] in self.params[n] else "$" + e[2]

    def stays(self, n, left, xs, parent):
        """Whoever may change this number, or make the list shorter, says that it still holds afterwards."""
        t = self.params[n][xs[0]][1]
        for h, ps in self.params.items():
            ways = self.g.writes.get(self.g.cname(self.fns[h]), {})
            for p, (mode, u) in ps.items():
                if mode != "edit" or u != t or h not in self.own:
                    continue
                goes = any(w == left[2][:len(w)] for w in ways.get(p, [()])) if left[0] == "path" else False
                if goes or any(w == xs[1][:len(w)] for w in ways.get(p, [()])):
                    mine = left if left[0] == "num" else ("path", p, left[2])
                    text = f"{shown(p, left[2])} < {shown(p, xs[1])}.len" if left[0] == "path" else f"{shown(p, xs[1])}.len > {left[1]}"
                    x, new = self.line("gives", h, self.fns[h][1], text, parent, n)
                    if new:
                        self.keep(h, {p}, text, x)
                        self.need(h, mine, (p, xs[1]), x, self.fns[h][1])
                        for s, env, _ in self.sets[h] if left[0] == "path" else ():
                            if s[3] == "=" and (p, left[2]) in self.paths(h, s[2], env):
                                self.want(h, self.origins(h, s[4], env), [(p, xs[1])], x, s[1])

    def made(self, n, left, xs, parent, at):
        """Something that this function has of its own. If one call has made it, that one can say what holds."""
        e = next((s[4] for s in nodes(self.fns[n][5]) if s[0] in ("let", "var") and s[2] == xs[0][1:]), None) if xs[0][0] == "$" else None
        e = e[2] if e and e[0] == "try" else e
        name = e and e[0] == "call" and self.callee(n, e, {})[0]
        if name not in self.own or left[0] == "path" and left[1] != xs[0]:
            return
        there = shown("result", xs[1])
        x, new = self.line("gives", name, self.fns[name][1], f"{shown('result', left[2])} < {there}.len" if left[0] == "path" else f"{there}.len > {left[1]}", parent, n)
        if new:
            for e, env, line in self.gives[name]:
                lists = [(r, (*w, *xs[1])) for r, w in self.paths(name, e, env)]
                self.want(name, [left] if left[0] == "num" else self.origins(name, e, env, left[2]), lists, x, line)

    def result(self, n, left, xs, parent, at):
        """What a function gives back leads into a list that it was handed."""
        _, name, args, env, steps = left
        if name not in self.own or ANY in steps:
            return
        t = self.g.type(self.fns[name][4], self.fns[name][1])
        for s in steps if (t := t[1] if isinstance(t, tuple) and t[0] == "or" else t) else ():
            t = dict(self.g.fields(t)).get(s) if isinstance(t, tuple) and t[0] == "struct" else None
        for p, a in zip(self.params[name], args):
            for r, w in self.paths(n, a, env):
                way = xs[1][len(w):]
                if r == xs[0] and xs[1][:len(w)] == w and word(t) and t[0] == "u" and self.fits(name, ("num", 0), (p, way)):
                    x, new = self.line("gives", name, self.fns[name][1], f"{shown('result', steps)} < {shown(p, way)}.len", parent, n)
                    for e, inner, line in self.gives[name] if new else ():
                        self.want(name, self.origins(name, e, inner, steps), [(p, way)], x, line)
                    return

    def every(self, n, left, xs, parent, at):
        """A number that lies in the elements of a list. If both lists stand in one record, that record says where the number leads."""
        root, steps = left[1:]
        i = len(steps) - 1 - steps[::-1].index(ANY)
        one, rest = steps[:i], steps[i + 1:]
        t = self.type_at(n, root, one[:-1]) if one else None
        if not self.fits(n, ("num", 0), xs) or not word(self.type_at(n, root, steps)) or ANY in one:
            return
        if not one:
            if n in self.own and self.fns[n][0] != "pub" and n not in self.handed and self.calls[n] and root[0] != "$" and xs[0][0] != "$":
                x = letter({root, xs[0]}, root)
                self.line("needs", n, self.fns[n][1], f"each {x} in {root}: {shown(x, rest)} < {shown(*xs)}.len", parent, n)
            return
        d = self.g.decls.get(t[1]) if isinstance(t, tuple) and t[0] == "struct" else None
        if not d or d[0] != "struct" or not self.ours(d[1]) or xs[0] != root or xs[1][:-1] != one[:-1] or not listed(dict(self.g.fields(t))[one[-1]]):
            return
        x, wrote = letter({f for f, _, _ in d[3]}, one[-1]), list(self.written(t, one[-1], rest))
        what, that = shown(x, rest), xs[1][-1]
        starts = {v[1]: v for _, vs, _, _ in wrote for v in vs if v[0] == "num"}
        strong, new = self.line("each", t[1], d[1], f"each {x} in {one[-1]}: {what} < {that}.len", parent, n)
        for k in sorted(starts):                            # an element may begin with a number that leads nowhere yet
            self.line("each", t[1], d[1], f"each {x} in {one[-1]}: {what} == {self.named(k)} or {what} < {that}.len", parent, n)
            self.want(n, [starts[k]], [xs], parent, at)
        for m, vs, (r, w), there in wrote if new else ():
            self.want(m, [v for v in vs if v[0] != "num"], [(r, (*w, that))], strong, there)

    def named(self, k):
        return next((d[2] for d in self.g.decls.values() if d[0] == "const" and k > 8 and self.g.const(("name", 0, d[2])) == k), str(k))

    def written(self, t, name, rest):
        """Whoever writes this part of an element: the function, what it can be, where the record is, and the line."""
        part = lambda e, fs: part(("dot", e[1], e, fs[0]), fs[1:]) if fs else e
        for m in self.own:
            for s, env, _ in self.sets[m]:
                for r, w in self.paths(m, s[2], env):
                    for i in range(len(w)):
                        way = w[i + 2:]
                        if w[i:i + 2] == (name, ANY) and way == rest[:len(way)] and self.type_at(m, r, w[:i]) == t:
                            yield m, self.origins(m, part(s[4], rest[len(way):]), env) if s[3] == "=" else [("?",)], (r, w[:i]), s[1]
        for op in ("add", "add_many"):
            for m, at, args, env, _ in self.moves[op]:
                for r, w in self.paths(m, args[0], env) if m in self.own else ():
                    if w and w[-1] == name and self.type_at(m, r, w[:-1]) == t:
                        yield m, self.origins(m, part(args[-1], rest), env), (r, w[:-1]), at


def letter(taken, name):
    return next(x for x in (*name[:1].lower(), *"xyzabcdef", "it") if x not in taken)


class Copy:
    """The program with these lines in it, in a folder of its own."""

    def __init__(self, r, folder):
        self.r, self.folder, files = r, Path(folder), {}
        for at, f in enumerate(r.g.files):
            if r.ours(at << 16):
                files[at] = Path(r.path_of(at << 16)).resolve()
        top = Path(*[a for a, *more in zip(*(f.parent.parts for f in files.values())) if all(a == b for b in more)])
        self.text = {at: f.read_text().split("\n") for at, f in files.items()}
        self.place = {at: self.folder / f.relative_to(top) for at, f in files.items()}
        self.main = self.folder / r.g.path.resolve().relative_to(top)
        for f in files.values():                            # C beside it may be asked for
            for c in (f.with_suffix(".c"), f.with_suffix(".h")):
                if c.exists():
                    (self.folder / c.relative_to(top)).parent.mkdir(parents=True, exist_ok=True)
                    shutil.copy(c, self.folder / c.relative_to(top))

    def write(self, lines, checks=(), joined=False):
        """Gives for each place of a line in the copy which one stands there: file and number as in every other place."""
        out, where, self.moved = self.put(join(lines) if joined else lines, checks)
        disk.SAW[0] = {}                                    # each file is read once in a run, and this one is another now
        for at, text in out.items():
            self.place[at].parent.mkdir(parents=True, exist_ok=True)
            self.place[at].write_text("\n".join(text))
        return where

    def put(self, lines, checks=()):
        doors = defaultdict(dict)
        for at, text in checks:
            doors[at][text] = 1
        behind, where, out, moved = defaultdict(list), {}, {}, {}
        for x in sorted(lines, key=lambda x: (x.at, "needs gives keep each".index(x.kind), x.text)):
            if x.kind == "each":
                d = self.r.g.decls[x.owner]
                behind[max(at for _, at, *_ in [*d[3], *((0, row[1]) for row in d[4])])].append(x)
            else:
                behind[-x.at].append(x)
        for at, text in self.text.items():
            new = out[at] = []
            for i, line in enumerate(text, 1):
                here = at << 16 | i
                if xs := behind.get(-here):
                    head, rest = parted(line)
                    deep = "\t" * (len(line) - len(line.lstrip("\t")) + 1)
                    new.append(head if rest else line)
                    for x in xs:
                        new.append(f"{deep}{'' if x.kind == 'each' else x.kind + ' '}{x.text}")
                        where[at << 16 | len(new)] = x
                    if rest:
                        new.append(deep + rest)
                elif here in doors:
                    head, rest = parted(line)
                    deep = "\t" * (len(line) - len(line.lstrip("\t")) + bool(rest))
                    new += [head] * bool(rest) + [f"{deep}assert {' and '.join(doors[here])}", deep + rest if rest else line]
                else:
                    new.append(line)
                moved[here] = at << 16 | len(new)
                for x in behind.get(here, ()):
                    new.append(f"\t{x.text}")
                    where[at << 16 | len(new)] = x
        return out, where, moved


def join(lines):
    """What a function needs, or gives, or a loop keeps, in as few lines as one can read."""
    rows = defaultdict(list)
    for x in sorted(lines):
        rows[x.kind, x.owner, x.at].append(x.text)
    out = []
    for (kind, owner, at), texts in rows.items():
        row = []
        for i, t in enumerate(texts):
            row.append(t)
            if kind == "each" or t.startswith("each ") or i + 1 == len(texts) or texts[i + 1].startswith("each ") or len(" and ".join([*row, texts[i + 1]])) > WIDE:
                out.append(Line(kind, owner, at, " and ".join(row)))
                row = []
    return out


def parted(line):
    """`fn f(x: u32): return x` is a head and what it does on the same line."""
    deep, quote = 0, None
    for i, c in enumerate(line):
        if quote:
            quote = None if c == quote and line[i - 1] != "\\" else quote
        elif c in "\"'":
            quote = c
        elif line[i:i + 2] == "//":
            break
        elif c in "([":
            deep += 1
        elif c in ")]":
            deep -= 1
        elif c == ":" and not deep:
            rest = line[i + 1:].strip()
            return line[:i + 1], "" if rest.startswith("//") else rest
    return line, ""


def asking(mine):
    """Ask only about these checks. All others were asked before, and what a line adds to them the last answer says."""
    def query(cbmc, text, seconds):
        codes = [c for c in dict.fromkeys(stops.CODE.findall(text)) if mine(int(c))]
        if not codes:
            return {"on": [], "guess": [], "open": [], "again": [], "calls": [], "back": True, "looked": 0}, True
        ask = lambda some: stops.known(cbmc, f"#define MINE(x) ({' || '.join(f'(x) == AT({c})' for c in some)})\n{text}", seconds)
        got, there = ask(codes)
        if isinstance(got, dict) or len(codes) == 1:
            return got, there
        with ThreadPoolExecutor(4) as pool:                 # all in one question was too much, so one for each
            each = [x for x, _ in pool.map(lambda c: ask([c]), codes)]
        good = [x for x in each if isinstance(x, dict)]
        if not good:
            return got, there
        lost = [[c] for c, x in zip(codes, each) if not isinstance(x, dict)]
        return {**good[0], "open": [o for x in good for o in x["open"]] + lost, "back": any(x["back"] for x in good), "looked": len(codes)}, there
    return query


def opened(x):
    """What is open: function, kind and place, and the other places that go with it. A function without an answer is open as a whole."""
    out, silent = {}, set()
    for d in x.fns:
        got = x.got.get(d[2])
        if not isinstance(got, dict) or not got["back"] and d[2] in x.told and "comes back" in str(x.told[d[2]]):
            silent.add(d[2])
            continue
        for code, *others in got["open"]:
            if int(code) >> 24 != MEMORY:
                out.setdefault((d[2], int(code) >> 24, int(code) & 0xffffff), []).extend(int(o) & 0xffffff for o in others)
    return out, silent


class Search:
    """Asks about the program with the guessed lines until all that are left are shown, and then leaves out what isn't needed."""

    def __init__(self, cbmc, path, seconds, folder, note=lambda *x: None):
        self.cbmc, self.path, self.seconds, self.note = cbmc, Path(path), seconds, note
        self.base = stops.look(cbmc, self.path, (), (), seconds)
        if self.base.g.errors:
            raise Wrong(self.base.g.errors[0].at, self.base.g.errors[0].what)
        self.r = Guesser(self.base.g)
        self.open, self.silent = opened(self.base)
        self.places = [k for k in self.open if k[1] == INDEX and k[0] in self.r.own]
        for n, _, at in self.places:
            for e, env, _ in self.r.uses[n]:
                if e[1] == at:
                    self.r.want(n, self.r.origins(n, e[3], env), self.r.paths(n, e[2], env), (n, at), at)
        self.guessed = frozenset(self.r.why)
        self.copy, self.checks = Copy(self.r, folder), {}   # a check for the author to write: where, what, and which places stand on it

    def ask(self, lines, checks=None, last=False):
        """What is open with these lines: the places that were open before, by where they stood, and the lines that aren't shown, each with where it fails."""
        where = self.copy.write(lines, self.checks if checks is None else checks, last)
        here, back = {self.copy.moved[at] for _, _, at in self.places}, {new: old for old, new in self.copy.moved.items()}
        mine = lambda code: (code >> 24 in (NEEDS, EACH)) or code >> 24 in (GIVES, KEEP) and code & 0xffffff in where or code >> 24 == INDEX and code & 0xffffff in here
        x = stops.look(self.cbmc, self.copy.main, (), (), self.seconds, query=None if last else asking(mine))
        if x.g.errors:
            raise Wrong(back.get(x.g.errors[0].at, x.g.errors[0].at), f"the lines that were guessed make no program: {x.g.errors[0].what}")
        now, silent = opened(x)
        fails = defaultdict(set)
        for (n, kind, at), others in now.items():
            for o in (at, *others):
                if o in where:
                    fails[where[o]].add((n, back.get(at, 0)))
        self.last = x
        for n in () if last else silent:                    # nobody knows what holds in there
            for line in lines:
                if line.owner == n and n not in self.silent or line.kind == "needs" and any(m == n for m, *_ in self.r.calls[line.owner]) or line.kind == "each" and any(k == "edit" for k, _ in self.r.params[n].values()):
                    fails[line].add((n, 0))
        return {(n, kind, back.get(at, 0)) for n, kind, at in now if at not in where}, dict(fails), silent

    def find_doors(self):
        """Where something fails although all other lines are taken to hold, a number comes in that nobody vouches for. One check there can make many places safe."""
        lines, found = set(self.guessed), defaultdict(set)
        for door, parents in self.r.enters.items():
            self.r.why[door] = {x for x in parents if isinstance(x, Line)}
            found[door] = set().union(*(self.below(x) if isinstance(x, Line) else {x} for x in parents))
        for turn in range(TURNS):
            by = defaultdict(set)                           # all that is checked before one statement counts as one check
            for (at, _), places in found.items():
                by[at] |= places
            new = [k for k in sorted(found, key=lambda k: (-len(by[k[0]]), k)) if len(by[k[0]]) >= FEW and k not in self.checks][:DOORS - len(self.checks)]
            self.checks.update((k, found[k]) for k in new)
            fails, before = self.ask(lines)[1], sum(map(len, found.values()))
            wrong = {x for x in fails if x.kind != "needs"}     # while it is taken to hold, it may hide where a number comes in
            for x in fails.keys() - wrong:
                for n, at in fails[x]:
                    if door := self.r.at_call(x, n, at):
                        found[door] |= self.below(x)
                        self.r.why[door].add(x)
            lines = lines - wrong
            if turn and not new and not wrong and sum(map(len, found.values())) == before:
                break
        self.note(f"{len(self.guessed)} lines could be missing, and {len({at for at, _ in self.checks})} checks where a number comes in")

    def below(self, x):
        """The open places that stand on this line."""
        seen, todo, out = {x}, [x], set()
        while todo:
            for y in self.r.why[todo.pop()] - seen:
                seen.add(y)
                (todo.append if isinstance(y, Line) else out.add)(y)
        return out

    def hold(self, lines):
        """Those of these lines that hold together, wherever they are asked for."""
        while True:
            left, fails, silent = self.ask(lines)
            closed = [k for k in self.places if k not in left and k[0] not in silent]
            self.note(f"with {len(lines)} lines {len(closed)} of {len(self.places)} places close, and {len(fails)} lines don't hold" + f". No answer about {', '.join(sorted(silent - self.silent))}" * bool(silent - self.silent))
            if not fails:
                return lines, closed
            lines = lines - fails.keys()

    def used(self, lines, closed):
        """Those that some closed place stands on, by way of what wanted what, and how far away."""
        wanted, far, deep = {(n, at) for n, _, at in closed}, {}, 1
        todo = {x for x in lines if self.r.why[x] & wanted}
        while todo:
            far.update(dict.fromkeys(todo, deep))
            todo, deep = {x for x in lines - far.keys() if self.r.why[x] & far.keys()}, deep + 1
        return far

    def touches(self, x):
        """The functions that this line, or this check, can help."""
        return self.r.helps[x] if isinstance(x, Line) else {next(n for n, d in sorted(self.r.fns.items(), key=lambda k: -k[1][1]) if d[1] <= x[0] and d[1] >> 16 == x[0] >> 16)}

    def follows(self, x, lines):
        """Does this line say nothing that another one doesn't say as well?"""
        same = lambda y: y != x and y[:3] == x[:3]
        if x.kind == "each" and " or " in x.text:           # `x.f == 0 or x.f < ys.len`
            head, rest = x.text.split(": ", 1)
            return any(same(y) and y.text == f"{head}: {rest.split(' or ', 1)[1]}" for y in lines)
        if m := re.fullmatch(r"(\S+)\.len > 0", x.text):    # `i < xs.len` says that too
            return any(same(y) and y.text.endswith(f" < {m[1]}.len") for y in lines)
        return False

    def related(self, lines, closed):
        """Only the lines that have to do with places that close, and how far each is away from one."""
        far = self.used(lines, closed)
        keep = {x for x in far if not self.follows(x, far)}
        return (set(lines), {x: far.get(x, 0) for x in lines}) if self.worse(keep, self.checks, closed) else (keep, far)

    def worse(self, keep, checks, closed):
        """Is any of this open again, or not shown any more?"""
        left, fails, silent = self.ask(keep, checks)
        return bool(fails or silent - self.silent or any(k in left for k in closed))

    def fewer(self, todo, keep, closed, until):
        """Each of these lines, or checks, is left out once. Those that help different functions are tried together."""
        while todo and time.time() < until:
            some, taken = [], set()
            for x in list(todo):
                near = self.r.why[x]                        # what it is there for. Without that nobody would miss it
                if not self.touches(x) & taken and not near & set(some) and not any(x in self.r.why[y] for y in some):
                    some.append(x)
                    taken |= self.touches(x)
                    todo.remove(x)
            left, fails, silent = self.ask(keep - set(some), self.checks.keys() - set(some))
            hurt = {k[0] for k in closed if k in left} | {n for sites in fails.values() for n, _ in sites} | silent - self.silent
            out = {x for x in some if not self.touches(x) & hurt} if hurt <= taken else set()
            rest = lambda out: (keep - out, {k: v for k, v in self.checks.items() if k not in out})
            if out and len(out) < len(some) and self.worse(*rest(out), closed):         # what stays may need them, and wasn't there just now
                for x in sorted(out, key=str):
                    out = out - {x} if self.worse(*rest({x}), closed) else out
                    if x in out:
                        keep, self.checks = rest({x})
            keep, self.checks = rest(out)
            self.note(f"{len(out)} of {len(some)} aren't needed, {len(todo)} to go")
        return keep

    def as_it_is(self, until):
        """The lines that hold as the program is, and what they close."""
        lines, closed = self.hold(set(self.guessed))
        if not closed:
            return set(), []
        keep, far = self.related(lines, closed)
        self.note(f"{len(keep)} of these lines have to do with the places that close")
        return self.hold(self.fewer(sorted(keep, key=lambda x: (far[x], x)), keep, closed, until()))

    def if_checked(self, until):
        """The checks that nobody makes yet, with the lines that would hold then and what they would close."""
        self.find_doors()
        if not self.checks:
            return set(), []
        lines, closed = self.hold(set(self.guessed))
        if not closed:
            return set(), []
        keep, _ = self.related(lines, closed)
        self.fewer(sorted(self.checks), keep, closed, until())
        return keep, closed


def records(g, t):
    """The names of all records in something."""
    out, todo = set(), [t]
    while todo:
        t = todo.pop()
        if isinstance(t, tuple) and not (t[0] == "struct" and t[1] in out):
            out |= {t[1]} if t[0] == "struct" else set()
            todo += [x for _, x in g.fields(t)] if t[0] == "struct" else t[1:]
    return out


def reached(laser, x, path, wheres):
    """Which of the new checks a run breaks that began at a `pub` function, and what that was given."""
    from inputs import by_c, found, sought
    codes = {n: some for n, all_ in sought(x).items() if (some := {k for k in all_ if k[0] >> 24 == ASSERT and k[0] & 0xffffff in wheres})}
    try:
        ways = found(laser, path, codes, x.g.under)[0] if codes else {}
    except laser.Mistakes:                                  # there are no runs for this program
        return {}
    return {wheres[code & 0xffffff]: told for (code, _), by in ways.items() if (told := by_c(x.g, by))}


def facts(laser, path, write=False, seconds=10):
    """Tells what is missing, or writes it into the program. What nobody checks yet is only told, because it is for the author to say what should happen there."""
    start = time.time()
    g = laser.program(path)
    look_at_all(g)
    laser.check(g)
    note = lambda x: print(f"{time.time() - start:4.0f} s: {x}", file=sys.stderr, flush=True)
    late = lambda: time.time() + max(20, LONGER * (time.time() - start))
    with tempfile.TemporaryDirectory() as folder:
        s = Search(laser.CBMC, path, seconds, folder, note)
        if not s.places:
            return print(f"No place in a list is open, so no line would help. {len(s.open)} other checks may fail" if s.open else "No check is open") or 0
        few, closed = s.as_it_is(late)
        left, fails, silent = s.ask(few, last=True)         # as `stops` will see it
        if fails:
            raise Wrong(next(iter(fails)).at, "the prover shows this line alone and not with the others: " + next(iter(fails)).text)
        shut, new, where = [k for k in s.open if k not in left and k[0] not in silent], s.copy.put(join(few), {})[0], s.r.g.where
        more, then = s.if_checked(late)
        doors = defaultdict(list)
        for at, text in sorted(s.checks) if set(then) - set(closed) else ():
            doors[at].append(text)
        if doors:
            s.ask(more, last=True)
            broken = reached(laser, s.last, s.copy.main, {new - 1: old for old, new in s.copy.moved.items() if old in doors})
        gained = set(then) - set(closed)
        print(f"{len(s.places)} places in lists may not be there, of {len(s.open)} open checks" + ". No line that this knows closes one. `stops --inputs` shows what breaks them" * (not few and not doors))
        if doors:
            print(f"Nobody makes sure of what comes in {'here' if len(doors) == 1 else f'at these {len(doors)} places'}. If it isn't so, what should happen?")
        for at in sorted(doors):
            on = {k[2] for k in then} & {p[1] for t in doors[at] for p in s.checks[at, t]}
            print(f"  {where(at)}: {' and '.join(doors[at])}      ({len(on)} places in lists stand on it)")
            print(f"    {broken[at]} breaks it, so say it there: `if not (\u2026): return \u2026`" if at in broken else "    No short run broke it. If it can happen, `if not (\u2026): return \u2026`. If you know that it can't, `assert \u2026` says so")
        if doors:
            print(f"Answer that first and ask again. Then about {len(join(more))} lines close {len(gained) + len(closed)} places. " + (f"As the program is, {len(join(few))} lines close {len(closed)}:" if few else "As the program is, no line closes one"))
        elif few:
            print(f"{len(join(few))} lines close {len(closed)} of them, and {len(shut)} checks in all:")
        for x in sorted(join(few), key=lambda x: (x.at, x.kind)):
            print(f"  {where(x.at)} {'record' if x.kind == 'each' else 'loop in' if x.kind == 'keep' else 'fn'} {x.owner}: {'' if x.kind == 'each' else x.kind + ' '}{x.text}")
        if kept := sorted({x.owner for x in few if x.kind == "each"} & set().union(*(records(s.r.g, t) for d in s.r.g.fns("pub") for _, _, t in s.r.g.params(d)))):
            print(f"C can hold {' and '.join(kept)}, so {'this is' if len(kept) == 1 else 'these are'} true as long as it hands back what this program left there")
        if few and write:
            for at, text in new.items():
                if text != s.copy.text[at]:
                    s.r.path_of(at << 16).write_text("\n".join(text))
            print("They are in the program now, and `stops` shows them")
        elif few:
            print(f"`facts {path.name} --write` writes them into the program")
        note("done")
    return 0 if few or doors else 1
