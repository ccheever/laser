"""What the front end found out about a program is kept, so that after a change it only works on what the change can have touched: LLP 0068.006.

- The text of a file is cut where declarations begin. One is only parsed when somebody asks for it, and of a function often the first line is enough.
- While the C of a function is written, every name that is looked up is noted. The C is good as long as the function and all of these stand there as they did, also those that nobody declared.
  For a type or a constant that means everything that it mentions, too, because what is known of a type is worked out once and then no longer looked up.
- Types, tables and helpers are kept with the functions that use them, and are as good as these.
- A copy for other types is kept like a function that somebody wrote, under its own name: it is good as long as the text that it is a copy of and all that its types mention are the same. It has no place of
  its own in a file, so it is there if somebody who is there asks for it. See generic.py.

Whatever this doesn't know well, it leaves to the ordinary way: `NotKept`. So it says nothing about mistakes in a program, and a mistake in here is a function that should have been written anew.
`tests/kept.py` makes changes and compares."""
import hashlib
import marshal
import os
import re
import sys
import zlib
from bisect import bisect_right
from pathlib import Path

import generic
from disk import cache, keep
from judge import TOOL, proved
from laws import wanted
from names import ANEW, AT_ONCE, CORES, TRIED, add_file, by_cores
from naming import NOTHING
from own import UNBUILT
from program import Program, named, promise, taken_type, waits
from syntax import Far, Parser, Wrong
from units import CODES, HERE, WORDS, Parts, door, end, units
from units import named as pieces_of
from within import all_filled

HEAD = re.compile(r"\n(?:(use|open|held|const|type|record|sum|law|fast|raw)|(?:(pub|extern|inline)[ \t]+)?(fn))[ \t]+(\w+)")      # see BEGINS in naming.py
SHIPS = re.compile(r"\bships\b")
NOTE = re.compile(r"""^([^"'\n]*?)//.*""", re.M)              # what it says is no name, but where there is a quote in front of it, that isn't sure
PLACED = re.compile(r"\bAT\$(\w+)\.(\d+)\.")
KINDS = {"record": "struct", "sum": "enum"}
DATA = ("struct", "enum", "const", "type")
SHARE = 30_000                                              # letters of S that are worth a process
FORM = 8                                                    # another number if what is kept looks different


class NotKept(Exception):
    """The ordinary way has to do this."""


def short(*texts):
    return hashlib.sha256("\0".join(texts).encode()).digest()[:12]


class Slice:
    """`way` is how its file is used: what its words mean, see `Unit` in naming.py, and what stands for those that it lacks.
    `first` is the first line if that is all that others see of it."""

    def __init__(self, kind, name, file, line, text, way):
        self.kind, self.name, self.file, self.line, self.text, self.way = kind, name, file, line, text, way
        self.at, (unit, given) = (file << 16) + line, way
        first = text[:text.find("\n") + 1].split("//")[0].rstrip()
        self.first = first if kind in ("fn", "pub") and first.endswith(":") else ""
        self.all = words = set(WORDS.findall(NOTE.sub(r"\1", text)))
        more = f"{name} {unit.name} {unit.stem} " * (kind in DATA) + unit.told(words, given)      # `x.f()` is looked for in the file of the record first
        self.hash = short(text, more)
        self.door = short("first", self.first, more) if self.first else self.hash

    def words(self, whole):
        """The names in it, as the rest of the program knows them."""
        unit, given = self.way
        out = self.all if whole or not self.first else set(WORDS.findall(self.first))
        return {unit.own.get(w, w) for w in out - given.keys()} | {t[1] for w in out & given.keys() for t in given[w]}


def cut(text, file, unit, given={}):
    """The declarations in a file, without a look inside."""
    marks, way = list(HEAD.finditer("\n" + text)), (unit, given)
    out, line, at = [], 1, 0
    if not marks or re.sub(r"//.*", "", text[:marks[0].start()]).strip():
        raise NotKept
    for m, after in zip(marks, [*(m.start() for m in marks[1:]), len(text)]):
        line += text.count("\n", at, m.start())
        at = m.start()
        kind = m[2] if m[2] in ("pub", "extern") else m[1] or m[3]
        if kind == "raw":
            raise NotKept
        if kind == "fast":
            if not re.match(r"\s*\d\w*\s*:", text[m.end() - 1:]):   # another body for a function, or instructions, and not a block for its loop
                raise NotKept
            kind = "block"
        name = (unit.own if kind == "block" else unit.called if kind not in ("use", "open", "held") else {}).get(m[4], m[4])
        out.append(Slice(KINDS.get(kind, kind), name, file, line, text[at:after].rstrip(), way))
    if {s.name for s in out if s.kind not in ("use", "open", "held", "block")} != unit.inside:
        raise NotKept
    return out


class Door(tuple):
    """A function of which only the first line was read, until somebody asks for what is in it."""

    def __getitem__(self, i):
        return self.whole()[i] if i == 5 or isinstance(i, slice) and (i.stop is None or i.stop > 5 or i.stop < 0) and (i.start or 0) < 6 else super().__getitem__(i)

    def __iter__(self):
        return iter(self.whole())

    def whole(self):
        name = super().__getitem__(2)
        self.decls.note(name, True)
        return generic.plainly(self.decls.full(name))


class Ends(dict):
    """Which names end so, for `x.f()`. Whoever looks here is noted, too."""

    def __init__(self, decls):
        super().__init__()
        self.decls = decls

    def __contains__(self, name):
        self.decls.note("." + name)
        return super().__contains__(name)

    def get(self, name, other=None):
        return super().get(name, other) if name in self else other


class Decls(dict):
    """Declarations that are parsed when somebody asks for them. It notes who asked for what, and whether the first line of a function was enough."""

    def __init__(self, g):
        super().__init__()
        self.g, self.slices, self.doors, self.texts, self.quiet = g, {}, {}, {}, False

    def note(self, name, whole=False):
        if self.g.asking and not self.quiet:
            names = self.g.asking[-1].names
            names[str(name)] = whole or names.get(name, False)      # one that was filled in is a `Given`, which `marshal` doesn't know

    def quietly(self, job):
        """What this looks at says nothing of whoever asks."""
        was, self.quiet = self.quiet, True
        try:
            return job()
        finally:
            self.quiet = was

    def parsed(self, s, text):
        """The declaration, and what it is made of."""
        p = Parser(text, s.file, s.way[1], s.way[0], first=s.line)
        d = p.file()
        if p.errors or len(d) != 1 or (not s.way[0].says(d[0]) if s.kind in ("use", "open", "held") else d[0][2] != s.name):
            raise NotKept
        if text is s.text:
            self.g.claimed.update(p.claimed)
        return d[0], (p.t, *p.spans.get(d[0][2], ()))

    def made(self, name, first):
        """A declaration, or only its first line."""
        d = self.read(name, first)
        if first or "with" not in self.slices[self.g.copies[name][0] if name in self.g.copies else name].all:
            return d
        try:
            return all_filled(self.g, d)
        except Wrong:
            raise NotKept

    def read(self, name, first):
        """The same as it was written. A copy is made of that of its text."""
        if name in self.g.copies:
            base, types = self.g.copies[name]
            if (base, first) not in self.texts:
                s = self.slices[base]
                plain, tokens = self.parsed(s, s.first + " pass" if first else s.text)
                self.texts[base, first] = self.quietly(lambda: generic.for_any(self.g, plain)), tokens
            d, tokens = self.texts[base, first]
            return generic.filled(d, generic.types_of(d, types), name, *tokens)
        s = self.slices[name]
        return self.parsed(s, s.first + " pass" if first else s.text)[0]

    def full(self, name):
        if name in self.g.before and not self.meant(name):
            raise NotKept
        if not super().__contains__(name):
            d = self.made(name, False)
            super().__setitem__(name, d if name in self.g.copies else generic.for_any(self.g, d))
        return super().__getitem__(name)

    def door(self, name):
        s = self.slices[self.g.copies[name][0] if name in self.g.copies else name]
        if not s.first:
            return self.full(name)
        if name not in self.doors:
            d = Door(self.made(name, True))
            d.decls = self
            self.doors[name] = d if name in self.g.copies else generic.for_any(self.g, d)
        return self.doors[name]

    def meant(self, name):
        """What this name stands for: a declaration or a copy, or None. A copy that was there last time comes back."""
        if name in self.slices or name in self.g.copies or super().__contains__(name):
            return name
        if name in self.g.before:
            base, types = self.g.before[name]
            self.quietly(lambda: generic.declare(self.g, self[base], generic.types_of(self[base], types), 0))
            return name if name in self.g.copies else None

    def __contains__(self, name):
        if type(name) is Far:                               # it is wrong here, and the ordinary way says why
            raise NotKept
        self.note(name)
        return self.meant(name) is not None

    def __getitem__(self, name):
        if type(name) is Far:
            raise NotKept
        self.note(name)
        n = self.meant(name)
        if n is None:
            raise NotKept                                   # the ordinary way has a better word for that
        return self.door(n) if n in self.slices or n in self.g.copies else super().__getitem__(n)

    def get(self, name, other=None):
        return self[name] if name in self else other

    def __setitem__(self, name, d):
        """Somebody makes a function out of a part of one. What that depends on is hard to say."""
        if self.g.asking:
            self.g.asking[-1].odd = True
        super().__setitem__(name, d)

    def all(self, *a):
        raise NotKept

    __iter__ = values = items = keys = all


class Asking:
    """What one function has asked for so far: names, and for each whether all of it matters, and what C needs to end an owner."""

    def __init__(self):
        self.names, self.ends, self.odd = {}, [], False


def before(way):
    """What was kept of a file."""
    try:
        form, tool, rest = marshal.loads(zlib.decompress(way.read_bytes()))
        os.utime(way)                                       # `tidy` throws away what was used longest ago
    except (OSError, ValueError, EOFError, TypeError, zlib.error):
        return {}
    return rest if form == FORM and tool == compiler_hash() else {}


def compiler_hash(known=[]):
    if not known:
        h = hashlib.sha256(sys.version.encode())
        for p in sorted([*HERE.glob("*.py"), *HERE.glob("*.h"), HERE / "c_names.txt"]):          # the last two say which names are free in C
            h.update(p.read_bytes())
        # @ref LLP 0068.031.000#review-revision — a replaced checker can have the same size and timestamp.
        h.update(repr(wanted()).encode())
        if TOOL.exists():
            h.update(TOOL.read_bytes())
        known.append(h.digest())
    return known[0]


class Old(dict):
    """A function as it was. Its text is only brought up to date if somebody has to write it out."""

    def __init__(self, known, g, at):
        super().__init__({k: v for k, v in known.items() if k != "text"}, at=at, record=[], places={})
        self.known, self.g = known, g

    def __missing__(self, key):
        if key != "text":
            raise KeyError(key)
        self["text"] = self.g.placed(self.known["text"])
        return self["text"]


class Kept(Program):
    """A program of which most is known from before."""

    def __init__(self, path):
        self.asking, self.slices, self.sums, self.news, self.means, self.blocks, self.shows = [], {}, {}, {}, {}, {}, False
        self.before, self.ours, self.own, self.leads = {}, {}, {}, {}     # copies that were there last time, and which function has which name in C
        super().__init__(path)
        if self.errors:
            raise NotKept
        for n, blocks in self.blocks.items():               # they belong to their function, wherever they stand
            if n not in self.slices or self.slices[n].kind not in ("fn", "pub"):
                raise NotKept
            s = self.slices[n]
            s.hash = short(s.hash.hex(), *(b.hash.hex() for b in blocks))
        self.begins = {**{n: s.at for n, s in self.slices.items()}, **{f"{k}_{n}": b.at for n, blocks in self.blocks.items() for k, b in enumerate(blocks)}}
        self.whose = {at: n for n, at in self.begins.items()}
        self.starts = sorted([*self.whose, *(i << 16 for i in set(self.first))])

    def load(self, path, at, stem="", given={}):
        if not isinstance(self.decls, Decls):
            self.decls = Decls(self)
            self.ends_in = Ends(self.decls)
            self.plan = generic.names_of(self, path)
        if self.has_loaded(path, at, stem, given):
            return
        unit = self.plan.of(path, stem)
        try:
            text = self.read(path) if unit.text is None else unit.text
        except OSError:
            raise NotKept
        first = add_file(self, generic.file_name(self, path), text)
        if len(self.files) > 256:
            raise NotKept
        self.views[first] = unit
        if unit.wrong:
            raise NotKept
        for s in cut(text, first, unit, given):
            if s.kind == "open":
                self.decls.parsed(s, s.text)
            elif s.kind == "held":
                self.keepers.setdefault(first, []).append(self.decls.parsed(s, s.text)[0])
            elif s.kind == "use":
                self.load(*(self.plan.leads(path, d := self.decls.parsed(s, s.text)[0]) or generic.found(self, path, d)))
            elif s.kind == "block":
                self.blocks.setdefault(s.name, []).append(s)
            elif s.name in self.slices or taken_type(s.kind, s.name):
                raise NotKept
            else:
                self.slices[s.name] = self.decls.slices[s.name] = s
                self.order.append(s.name)
                if s.name in self.plan.fronts:
                    self.stems[s.name] = self.plan.fronts[s.name]
                for w in generic.ends_of(self, s.name) if s.kind in ("fn", "pub", "extern") else ():
                    self.ends_in.setdefault(w, []).append(s.name)
                if s.kind in ("fn", "pub"):
                    self.ours[self.prefix + s.name] = s.name

    def settle(self):
        pass                                                # each declaration when somebody asks for it

    def aside(self):
        """`Decls` is one for both, so what is known of copies has to be as well."""
        g = super().aside()
        g.copies, g.stems, g.before, g.ours, g.sums = self.copies, self.stems, self.before, self.ours, self.sums
        return g

    def in_text(self, name):
        return name in self.slices

    def taken(self, name):
        self.before.pop(name, None)                         # whoever makes it now looks at it as if it were new
        return name in self.decls

    def add_copy(self, name, d, by):
        self.sums.pop((name, True), None), self.sums.pop((name, False), None)
        if d[0] == "anyfn":
            self.ours[self.prefix + name] = name

    def knew(self, copies):
        """These copies were there before. Those that are still asked for come back."""
        self.before.update({n: x for n, x in copies.items() if x[0] in self.slices and n not in self.copies})
        self.ours.update({self.prefix + n: n for n, (base, _) in self.before.items() if self.slices[base].kind == "fn"})
        for n, (base, types) in self.before.items():
            generic.SAID.setdefault(n, generic.with_types(base, types))

    def fns(self, *kinds):
        return [self.decls[n] for n in self.order if self.slices[n].kind in kinds]

    def alone(self):
        """As in Program."""
        return [d for n, s in self.slices.items() if s.kind in ("fn", "pub") and self.first[s.at >> 16] == 0 and SHIPS.search(s.text) and any((promise(generic.plainly(d := self.decls.full(n))) or [0])[1:])]

    def slice(self, name):
        """The text that a declaration, or a copy, is made of."""
        x = self.copies.get(name) or self.before.get(name)
        return self.slices.get(x[0] if x else name)

    def as_it_was(self, name, asked):
        """Is all that this one asked for the same as then?"""
        return self.slice(name) and all(self.sum(*m) == h for m, h in asked)

    def all_copies(self):
        return {**self.before, **self.copies}

    def c_copies(self):
        return {self.prefix + n for n in self.all_copies()}

    def parsed(self):
        return dict.items(self.decls)

    def at_of(self, name):
        return self.slices[name].at

    def waits(self, d):
        return False                                        # those that do are left to the ordinary way

    # Where checks stand: so many lines from the start of a declaration, so that it can move.
    def loose(self, text):
        def one(m):
            code = int(m[1])
            at = code & 0xffffff
            start = self.starts[bisect_right(self.starts, at) - 1]
            if start not in self.whose:                     # in words that the file was given
                raise KeyError(start)
            return f"AT${self.whose[start]}.{at - start | code >> 24 << 24}."
        return CODES.sub(one, text)

    def placed(self, text):
        return PLACED.sub(lambda m: f"AT${self.begins[m[1]] + int(m[2])}", text)

    # What a declaration is, in a few bytes.
    def sum(self, name, whole):
        """`whole` is False if only the first line of a function matters. What a record or a constant mentions always matters. Of what a function mentions, records and constants do."""
        if name[:1] == ".":                                 # which names end so, in which files, and if these let others say it behind a dot
            units = [(n, self.slices[n].way[0] if n in self.slices else NOTHING) for n in dict.get(self.ends_in, name[1:], ())]
            return short(*(x for n, u in units for x in (n, u.name, str(name[1:] in u.dots))))
        if (name, whole) not in self.sums and (name in self.copies or name in self.before):
            base, types = self.copies.get(name) or self.before[name]
            types = [generic.written(t) for t in types]
            self.sums[name, whole] = hashlib.sha256(b"".join([self.sum(base, whole), repr(types).encode(), *(self.sum(n, True) for n in sorted(named(types)))])).digest()[:12]
        elif name not in self.slices and (name, whole) not in self.sums:
            return b""
        if (name, whole) not in self.sums:
            sums = [s.hash if all_ or s.kind in DATA else s.door for n, all_ in set().union([(name, whole)], *map(self.behind, self.next(name, whole))) for s in [self.slices[n]]]
            self.sums[name, whole] = hashlib.sha256(b"".join(sorted(sums))).digest()[:12]
        return self.sums[name, whole]

    def next(self, name, whole):
        data = self.slices[name].kind in DATA
        return [(m, its) for m in self.mentioned(name, whole or data) for its in [self.slices[m].kind in DATA] if data or its]      # a field can be called like a function

    def behind(self, x):
        """`x` and all that it leads to. The same few records are behind nearly every function, so this is kept."""
        if x not in self.leads:
            out, todo = set(), [x]
            while todo:
                y = todo.pop()
                if y in self.leads:
                    out |= self.leads[y]
                elif y not in out:
                    out.add(y)
                    todo += self.next(*y)
            self.leads[x] = out
        return self.leads[x]

    def mentioned(self, name, whole):
        if (name, whole) not in self.mentions:
            self.mentions[name, whole] = {w for w in self.slices[name].words(whole) if w in self.slices} - {name}
        return self.mentions[name, whole]

    def reach(self, name, calls):
        """As in Program, and all of it is noted."""
        out, todo = set(), [name] if name in self.decls else []
        while todo:
            n = todo.pop()
            if n not in out:
                out.add(n)
                self.decls.note(n, True)
                if n not in self.means:
                    self.means[n] = named(self.decls.full(self.decls.meant(n)))
                todo += [m for m in generic.meant_in(self, self.means[n]) if calls or self.slice(self.decls.meant(m)).kind in DATA]
        return out

    def ending(self, t, d):
        self.asking[-1].ends.append(super().ending(t, d))

    def reached(self, roots):
        """As in Program, and what waited is written now."""
        out, todo = {}, list(roots)
        while todo:
            n = todo.pop()
            if n in out or n in self.externs:
                continue
            if n not in self.made and n in self.slices and self.slices[n].kind == "extern":
                self.function(self.decls.full(n))
                continue
            if n not in self.made and n in self.ours:
                self.function(self.decls.full(self.ours[n]))
            if n in self.made:
                out[n] = self.made[n]
                todo += sorted(self.made[n]["calls"], reverse=True)
        self.names_over()
        if self.errors:
            raise NotKept
        return out

    def written(self, roots):
        """What a function asks here is no longer about itself, so nothing is noted for it."""
        was, self.asking = self.asking, []
        try:
            return self.reached(roots)
        finally:
            self.asking = was

    def function(self, d):
        """As it was, or written anew. Whoever calls it only hears what it gives, and its body waits until somebody wants it."""
        if self.cname(d) in self.made or d[0] == "extern":
            return super().function(d)
        if self.asking and (d[2] in self.slices or d[2] in self.copies):       # a part of the caller that became a function doesn't wait
            self.params(d)
            return {"gives": self.type(d[4], d[1]) if d[4] else None}
        d = self.decls.full(d[2]) if isinstance(d, Door) else d     # `ships` doesn't stand in the first line
        self.asking.append(Asking())
        try:
            if self.copies.get(d[2], (None,))[0] in self.blocks:        # a function for many types has no blocks, and the ordinary way says so
                raise NotKept
            if d[2] in self.blocks:
                blocks = [generic.as_in(self, self.decls.parsed(b, b.text)[0]) for b in self.blocks[d[2]]]
                if self.shows and proved(self, d[2], blocks):       # the ordinary way says why not
                    raise NotKept
            made = super().function(d)
            wall = self.door(d) if d[0] == "pub" and not made.get("wrong") else None
        finally:
            mine = self.asking.pop()
        if made.get("wrong") or self.errors:
            raise NotKept
        mine.names[d[2]] = True
        for x in made["calls"]:
            if x in self.made and x not in self.ours:
                if x in self.externs and x in self.slices and self.slices[x].kind == "extern":
                    mine.names[x] = True
                else:
                    mine.odd = True       # it handed out a part of itself
        self.news[d[2]] = mine, wall
        return made


def about(x):
    """What others may ask of a function: what it may move, and which names in it hang on what somebody else moves. Where that stands is only told by the ordinary way."""
    return {"moves": dict.fromkeys(x["moves"], 0), "open_names": [(*q[:3], "", 0) for q in x["open_names"]]} if "moves" in x else {}


def place_of(path, kind):
    return cache() / f"{hashlib.sha256(str(Path(path).resolve()).encode()).hexdigest()[:40]}.{'tried.' * TRIED[0]}{kind}"


def opened(path):
    g = Kept(path)
    if any(s.kind in ("fn", "pub") and "wait" in s.text and waits(generic.plainly(g.decls.full(n))[5]) for n, s in g.slices.items()):
        raise NotKept                                       # what such a function remembers depends on more than others can see of it
    return g


def kept_laws(path, only, law, never_stops):
    """A program and the laws with these names, or NotKept. It has the C of what the laws call. What nobody has looked at since it changed is looked at too, so that a mistake is told wherever it is."""
    g, out, place = opened(path), [], place_of(path, "seen")
    seen, copies, known = before(place) or ({}, {}, {})
    for n in generic.all_named(g, only):
        s, door_ = g.slices.get(n), g.slices.get(n.removesuffix("_never_stops")) if n.endswith("_never_stops") else None
        d = g.decls.full(n) if s and s.kind == "law" else g.decls.full(door_.name) if door_ and door_.kind == "pub" else None
        if not d or not s and isinstance(d[4], tuple) and d[4][0] == "or":
            raise NotKept
        out.append((n, *(law(g, n, g.params(d), d[5], d[1]) if s else never_stops(g, d))))
    g.knew(copies)
    good = {n: e for n, e in seen.items() if g.as_it_was(n, e)}
    look(g, [n for n in g.slices if n not in good and n not in g.news], law)
    good = asked_for(g, {n: e for n, e in good.items() if n not in g.news}, lambda n: good[n], lambda names: look(g, names))
    g.elsewhere = {n: x for n, x in known.items() if g.ours.get(n) in good}
    g.names_over()
    if g.errors:
        raise NotKept
    new = {n: [(m, g.sum(*m)) for m in sorted(x.names.items())] for n, (x, _) in g.news.items() if n in g.slices or n in g.copies}
    if {**good, **new} != seen:
        known = {**g.elsewhere, **{n: about(x) for n, x in g.made.items() if g.ours.get(n) in new}}
        keep(place, zlib.compress(marshal.dumps((FORM, compiler_hash(), ({**good, **new}, still(g, {**good, **new}.values()), known))), 1))
    return g, out


def look(g, names, law=None):
    """Work on these declarations, whatever they are, so that `g.news` has them. On laws only with `law`: a library has none."""
    for n in names:
        if n in g.news:
            continue
        kind, d = g.slice(n).kind, g.decls.full(n)
        if kind in ("fn", "pub") and d[0] != "anyfn":
            g.function(d)
        else:                                               # of a function for any type there is nothing to say before somebody has a type
            if n in g.blocks:
                raise NotKept
            g.asking.append(Asking())
            if kind == "law" and law:
                law(g, n, g.params(d), d[5], d[1])
            elif kind in DATA and d[0] != "anystruct":
                g.declared(d)
            g.news[n] = g.asking.pop(), None
            g.news[n][0].names[n] = True
        if g.errors:
            raise NotKept
    if g.own:                                               # all loops of these at once
        from own import settle
        settle(g)
        g.own = {}                                          # there may be more to look at later


def asked_for(g, good, names_of, look_at):
    """Those entries that are still there: all that stand in a file, and copies that somebody asks for who is there. Copies that are new are looked at, too.
    `names_of` gives what was noted for an entry."""
    there, now, parts = set(), list(g.slices), set()
    while now := now + sorted(n for n in g.news if not g.slice(n) and n not in parts):       # a part of a function that became one asks for copies too
        parts |= {n for n in now if not g.slice(n)}
        more = set()
        for n in now:
            more |= {m for m in (g.news[n][0].names if n in g.news else [m for (m, _), _ in names_of(n)] if n in good else ()) if (m in g.copies or m in g.before) and g.slice(m).kind == "fn"}
        now = sorted(more - there)
        there |= more
        look_at([n for n in now if n not in good and n not in g.news])
    return {n: e for n, e in good.items() if n in g.slices or n in there}


def still(g, entries):
    """The copies that these speak of, and those in their types."""
    every, out = g.all_copies(), set()
    todo = [m for e in entries for (m, _), _ in e if m in every]
    while todo:
        n = todo.pop()
        if n not in out:
            out.add(n)
            todo += [m for m in named([generic.written(t) for t in every[n][1]]) if m in every]
    return {n: x for n, x in every.items() if n in out}


def side_by_side(g, names):
    """The same in several processes, if there is enough to do. What they found out, or nothing for those names that are left."""
    much = sum(len(g.slice(n).text) for n in names)
    many = min(12, AT_ONCE[0], much // SHARE)
    if many < 2 or not hasattr(os, "fork"):
        return {}, {}, {}
    shares, now = [[]], 0
    for n in names:
        if now > much / many:
            shares.append([])
            now = 0
        shares[-1].append(n)
        now += len(g.slice(n).text)
    pipes, entries, pieces, copies, wrong = [], {}, {}, {}, False
    for share in shares:
        out, in_ = os.pipe()
        pid = os.fork()
        if not pid:
            try:
                got = b""
                look(g, share)
                walls = {g.cname((g.slice(n).kind, 0, n)): w for n, (_, w) in g.news.items() if w}
                got = marshal.dumps(found(g, Parts(g, [], {**dict.fromkeys(g.ours), **g.made}, walls, g.finals, False, pieces_of(g), copies=g.c_copies()), {}, {}, walls))
            finally:                                        # nothing of the parent is to be ended or written here
                with os.fdopen(in_, "wb") as f:
                    f.write(got)
                os._exit(0)
        os.close(in_)
        pipes.append((pid, out))
    for pid, out in pipes:
        with os.fdopen(out, "rb") as f:
            got = f.read()
        os.waitpid(pid, 0)
        if got:
            a, b, c = marshal.loads(got)
            entries.update(a), pieces.update(b), copies.update(c)
        wrong |= not got
    if wrong:
        raise NotKept
    return entries, pieces, copies


def kept_library(path, tables, write=units):
    """The units of a program, or what else `write` makes of its parts, or NotKept."""
    g, place = opened(path), place_of(path, "front")
    if not CORES[0] and by_cores(g.texts):
        raise NotKept                                       # `ready` takes that out of the whole program
    g.apart, g.marks, g.slow, g.jumps, g.hands, g.own, g.refused, g.shows = True, False, {} if wanted() else None, True, True, {}, [], True
    entries, pieces, copies = not ANEW[0] and before(place) or ({}, {}, {})
    g.knew(copies)
    cname = lambda n: g.cname((g.slice(n).kind, 0, n))
    good, changed = {n: e for n, e in entries.items() if g.as_it_was(n, e["names"])}, False

    def look_at(names):
        nonlocal changed
        more, others, copies = side_by_side(g, names)
        g.knew(copies)
        good.update(more), pieces.update(others)
        changed |= bool(more)
        for n, e in more.items():
            old(n, e)
        look(g, [n for n in names if n not in more])

    def old(n, e):
        if "made" in e:
            g.made[cname(n)] = Old(e["made"], g, g.slice(n).at)
    for n, e in good.items():
        old(n, e)
    # Mistakes in what nobody uses are told too, so everything that is new is looked at.
    look_at([n for n in g.slices if n not in good])
    good = asked_for(g, good, lambda n: good[n]["names"], look_at)
    changed |= good.keys() != entries.keys()
    function = lambda n: "made" in good[n] if n in good else cname(n) in g.made
    alone = [g.cname(d) for d in g.alone() if d[0] == "fn"]
    some = g.reached([*([cname(n) for n, s in g.slices.items() if s.kind == "pub"] or [cname(n) for n, s in g.slices.items() if s.kind == "fn" and function(n)]), *alone])
    # What good functions use, and what that uses.
    known, shared = {}, {}
    todo = [x for n, e in good.items() if function(n) for x in (cname(n), *([door(cname(n))] if e["wall"] else []), *map(end, e["ends"]))]
    while todo:
        x = todo.pop()
        if x not in known and x in pieces:
            uses, spots, told, size, form, text = pieces[x]
            known[x] = uses, [g.begins[s] for s in spots], told, size, form
            if text:
                shared[x] = g.placed(text)
            todo += [y for y in uses if y not in g.ours]    # a function that is called may be a new one
    walls = {cname(n): w for n, (_, w) in g.news.items() if w}
    finals = dict(g.finals)
    for n, e in good.items():
        if function(n):
            if e["wall"]:
                walls[cname(n)] = shared.pop(door(cname(n)))
            for x in e["ends"]:
                finals[x] = shared.pop(end(x), None) or finals[x]
    ends = {x: 0 for n in g.order for x in (good[n]["ends"] if n in good else g.news[n][0].ends if n in g.news else ())}      # as the ordinary way has them
    finals = {**{x: finals[x] for x in ends if x in finals}, **finals}
    walls = {f: walls[f] for f in map(cname, g.order) if f in walls}
    shared.update(pieces_of(g))
    once = any("once_(" in x["text"] for x in some.values() if not isinstance(x, Old))
    parts = Parts(g, [f'#include "{h}"' for h, there in (("blocks.h", g.blocks), ("lists.h", True), ("once.h", once)) if there], some, {f: w for f, w in walls.items() if f in some}, finals, once, shared, known, g.c_copies())
    out = write(parts, tables)
    if g.slow is not None:
        g.slow.update((g.slice(n).at + k, UNBUILT) for n, e in good.items() for k in e.get("slow", ()))
    if g.news or changed:
        parts.functions = g.made                            # also those that nobody calls
        keep(place, zlib.compress(marshal.dumps((FORM, compiler_hash(), found(g, parts, good, pieces, walls))), 1))
    return out


def found(g, parts, good, pieces, walls):
    """What there is to keep of declarations and of pieces of C, and the copies that they speak of. `good` and `pieces` are from before."""
    entries, kept, todo = dict(good), {}, []
    parts.texts.update({door(n): x for n, x in walls.items()})
    for n, (mine, wall) in g.news.items():
        if mine.odd or not g.slice(n):                      # or a part of a function that became one
            continue
        entries[n] = e = {"names": [(m, g.sum(*m)) for m in sorted(mine.names.items())], "wall": bool(wall), "ends": mine.ends}
        if g.slow and (slow := [at - g.slice(n).at for at, why in g.slow.items() if why == UNBUILT and g.starts[bisect_right(g.starts, at) - 1] == g.slice(n).at]):
            e["slow"] = slow
        if g.slice(n).kind in ("fn", "pub") and (x := g.made.get(g.cname(("fn", 0, n)))):
            try:
                e["made"] = {"head": x["head"], "text": g.loose(x["text"]), "calls": x["calls"], "gives": x["gives"], **about(x)}
            except KeyError:                                # in words that the file was given
                del entries[n]
    for n, e in entries.items():
        if "made" in e:
            f = g.cname((g.slice(n).kind, 0, n))
            todo += [f, *([door(f)] if e["wall"] else []), *map(end, e["ends"])]
    while todo:
        x = todo.pop()
        if x in kept or x in g.ours and (x not in g.made or x not in pieces and isinstance(g.made[x], Old)):
            continue
        if x in pieces and x in parts.pieces and parts.pieces[x][2] == pieces[x][2]:
            kept[x] = *pieces[x][:4], parts.pieces[x][4], *pieces[x][5:]    # its shape may be known only now
        else:
            uses, spots, told, size, form = parts.piece(x)
            try:
                kept[x] = sorted(uses), [g.whose[s] for s in spots], told, size, form, None if x in g.made and x not in g.externs else g.loose(parts.texts[x])
            except KeyError:
                continue
        todo += kept[x][0]
    return entries, kept, still(g, [e["names"] for e in entries.values()])
