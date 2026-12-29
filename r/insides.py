"""What can lie in something of a type, for the look at who holds what: the parts that can be references, and which bytes they are. See holds.py."""
from generic import function as is_function
from kept import Asking
from program import BITS, REALS, vec
from syntax import Wrong
from traces import steps

PIECES, ROW = 40, 8                                         # something with more parts than that is one thing, and so is an array with more elements


class Insides:
    def within(self, seen, ts):
        """These records and all in them."""
        for t in ts:
            d = self.g.decls.get(t, " ") if isinstance(t, str) else " "
            if d[0] == "struct" and t not in seen:
                seen = self.within(seen | {t}, [x for _, _, x in d[3]])
        return seen

    def type(self, t, at=0):
        """The type that these words mean, or None if that isn't known, and then it is as suspicious as can be."""
        try:
            return t if is_function(t) else self.g.type(t, at)
        except (Wrong, TypeError, KeyError):
            return None

    def is_plain(self, name, part):
        """Does its author say that this part of a record or a sum, or what a function is given there, is no reference?"""
        return part == "_" or (name, part) in self.plain or name in getattr(self.g, "copies", ()) and (self.g.copies[name][0], part) in self.plain

    def wordy(self, t, around=()):
        """Can a reference be in there?"""
        if is_function(t):
            return False
        if t is None or t in ("u32", "u64") or t in around:
            return t not in around
        if isinstance(t, str) or vec(t):
            return vec(t) and t[1] in ("u32", "u64")
        if t[0] == "or":
            return t[1] is not None and self.wordy(t[1], around)
        if t[0] in ("array", "loan", "list"):
            return self.wordy(t[1], around)
        d = self.g.decls.get(t[1], " ") if t[0] in ("struct", "enum") else " "
        parts = [(n, x) for n, _, x in d[3]] if d[0] == "struct" else [(f"{case}.{n}", x) for case, fs, _ in d[3] for n, x in fs] if d[0] == "enum" else [(None, None)]
        return any(not self.is_plain(t[1], n) and self.wordy(self.type(x), (*around, t)) for n, x in parts)

    def ways_in(self, t):
        """Each part of something of this type that can have a reference in it, and the type of that part. What nobody can take apart, or has very many of them, is one thing."""
        return self.once(("parts", t), lambda: got if len(got := self.spread(t)) <= PIECES else [("", t)])

    def once(self, key, job):
        """Worked out once, and whoever wants it has asked for all that this did."""
        g = self.g
        if key not in self.memo:
            if self.old:
                g.asking.append(Asking())
            try:
                got = job()
            finally:
                names = g.asking.pop().names if self.old else {}
            self.memo[key] = got, names
        got, names = self.memo[key]
        if names and g.asking:
            mine = g.asking[-1].names
            mine.update({n: whole or mine.get(n, False) for n, whole in names.items()})
        return got

    def size(self, t):
        """How many bytes this takes in memory, or None. See `Program.size`."""
        return self.once(("size", t), lambda: self.sized(t))

    def sized(self, t):
        if not isinstance(t, tuple) or vec(t):
            return self.g.size(t) if t in BITS or t in REALS or vec(t) else None
        d = self.g.decls.get(t[1], " ") if t[0] == "struct" else " "
        if t[0] == "array" and type(t[2]) is int:           # there can be billions
            return (size := self.size(t[1])) and size * t[2]
        its = [self.size(self.type(x)) for _, _, x in d[3]] if d[0] == "struct" else [None]
        return None if None in its else sum(its)

    def bytes_of(self, t, way):
        """From which byte to which one this part lies in something of this type, or None if that isn't known."""
        lo = 0
        for step in steps(way):
            d = self.g.decls.get(t[1], " ") if isinstance(t, tuple) and t[0] == "struct" else " "
            if isinstance(t, tuple) and t[0] == "array" and step != "[*]":
                size, t = self.size(t[1]), t[1]
                before = [size and size * int(step[1:-1])]
            elif d[0] == "struct" and (its := [n for n, _, _ in d[3]]) and step[1:] in its:
                i = its.index(step[1:])
                before, t = [self.size(self.type(x)) for _, _, x in d[3][:i]], self.type(d[3][i][2])
            else:
                return None
            if None in before:
                return None
            lo += sum(before)
        size = self.size(t)
        return size and (lo, lo + size)

    def spread(self, t):
        kind = t[0] if isinstance(t, tuple) else None
        if kind == "or":
            return self.ways_in(t[1]) if t[1] is not None else []
        if not self.wordy(t):
            return []
        if kind == "array" and type(t[2]) is int and t[2] <= ROW:
            return [(f"[{i}]{x}", u) for i in range(t[2]) for x, u in self.ways_in(t[1])]
        d = self.g.decls.get(t[1], " ") if kind in ("struct", "enum") else " "
        its = [(f".{n}", n, x) for n, _, x in d[3]] if d[0] == "struct" else [(f".{case}.{n}", f"{case}.{n}", x) for case, fs, _ in d[3] for n, x in fs] if d[0] == "enum" else None
        if its is None:
            return [("", t)]
        return [(way + x, u) for way, n, to in its if not self.is_plain(t[1], n) for x, u in self.ways_in(self.type(to))]
