"""`with m.hold(x):` does what `hold` says, then the block, and undoes it on every way out: LLP 0068.028.003.

In `hold` stands `undone by drop(held)`. So the block begins with `let was = m.held()` and ends with `m.drop(was)`, at its end and at each `return`, `try`, `break` and `continue` that leads out.
Calls beside each other that are undone in the same way are undone once. The parser gives `("with", at, calls, [], body)`, and here the other two calls get their names, so that whoever reads a
tree finds all that it calls. For each of the calls there is then a list of what undoes it: one call, or none if an earlier one does that."""
from naming import no_function
from names import Frame, bound, facts, leaves, line_in, nodes
from syntax import Wrong


def undone_by(g, name):
    """The functions that undo this one, and that say how far to go back, as they stand in it."""
    d = g.decls.get(name, " ")
    d = d[4] if d[0] == "anyfn" else d
    said = facts(d[5], "undone") if d[0] in ("fn", "pub") else ()
    return said[0][2:] if said else None


def typed(g, d):
    """The types of the names in a function, or what they get, as far as anybody can see that before there are types."""
    types = {}
    for x in nodes(d):
        if x[0] in ("let", "var", "place", "for", "match", "open"):
            t = x[3] or x[4] if x[0] in ("let", "var") else x[4] if x[0] == "place" else None
            for n in bound(x):
                types[n] = t if types.get(n, t) == t else None
    of = d if d[0] in ("fn", "pub", "law", "anyfn") else g.decls.get(d[2], " ") if type(d) is tuple else " "      # or another body for a function
    of = of[4] if of[0] == "anyfn" else of
    return {**types, **{n: t for _, n, t in of[3]}} if of[0] in ("fn", "pub", "law") else types


def type_of(g, e, types, deep=0):
    """The record that this is, or None if nobody can see that."""
    from generic import plainly
    t, d = None, " "
    if type(e) is str or deep > 9:
        t = e
    elif e[0] == "name":
        t = types.get(e[2])
    elif e[0] == "dot":
        d = g.decls.get(type_of(g, e[2], types, deep + 1) or "", " ")
        t = next((t for n, _, t in d[3] if n == e[3]), None) if d[0] == "struct" else None
    elif e[0] in ("make", "call"):
        t = e[2] if e[0] == "make" else e[2][2] if e[2][0] == "name" else None
        d = plainly(g.decls.get(t, " ")) if isinstance(t, str) else " "
        t = t if d[0] == "struct" else d[4] if d[0] in ("fn", "extern") else None
    if type(t) is tuple and len(t) > 1 and type(t[1]) is int and deep < 9:
        return type_of(g, t, types, deep + 1)
    for _ in range(9):
        d = g.decls.get(t, " ") if isinstance(t, str) else " "
        t = d[3] if d[0] == "type" else t
    return t if isinstance(t, str) else None


def ways_of(g, call, types):
    """In which ways the functions are undone that can be meant here."""
    from generic import meant_in, plainly
    dot, f = call[2][0] == "dot", call[2][-1]
    ds = [plainly(g.decls[n]) for n in meant_in(g, ["." + f if dot else f])]
    t = type_of(g, call[2][2], types) if dot else None
    near = [d for d in ds if d[0] in ("fn", "pub", "extern") and d[3] and type_of(g, d[3][0][2], {}) == t] if t else []
    return {undone_by(g, d[2]) for d in near or ds}


def unsaid(g, f):
    d = g.decls.get(f, " ")
    if d[0] == "extern":
        return f"{f} is in C, so nothing says how it is undone. A function around it can say that: `undone by drop(held)`"
    return f"nothing says how {f} is undone. If `drop(edit m, was)` does that, and `held(m)` gives what `was` is, `undone by drop(held)` belongs into {f}, beside `needs` and `gives`"


def filled(g, e, types, deep, later=False):
    """This block with all the calls that belong to it. `deep`: how many others are around it, so that each has a name of its own for how far to go back. `later`: this is for any type, and what isn't
    clear now will be once the type is known."""
    from generic import Given, said
    from lists import MOVES
    _, at, calls, _, body = e
    starts, undo, last = [], [], None
    for i, (_, here, whole) in enumerate(calls):
        call = whole[2] if whole[0] == "try" else whole
        if call[0] != "call" or call[2][0] not in ("name", "dot"):
            raise Wrong(here, "`with` takes calls of functions that say how they are undone, `with m.hold(x):`")
        dot, f = call[2][0] == "dot", call[2][-1]
        ways = ways_of(g, call, types)
        if not ways:
            raise Wrong(here, no_function(g, f) if not dot or f not in MOVES else f"nothing says how `{f}` is undone, which every list has. A function around it can say that: `undone by drop(held)`")
        if len(ways) > 1 and later:
            return e
        if len(ways) > 1:
            raise Wrong(here, f"there are several functions {said(f)}, and they are undone in different ways. Say which one this is, without the dot")
        way = ways.pop()
        if not way:
            raise Wrong(here, unsaid(g, f))
        of = call[2][2] if dot else call[3][0] if call[3] else ("num", here, 0)
        of = of[3] if of[0] == "label" else of
        of = of[2] if of[0] in ("edit", "shared") else of
        x = of
        while x[0] == "dot":
            x = x[2]
        if x[0] != "name":
            raise Wrong(here, "what this changes has to be found again when the block ends, so give it a name first" if dot or call[3] else
                        f"{f} takes nothing, so nobody could say what is to be undone: lend it what it changes. What instructions change in the processor is a device too, `raw record Mask: held: bool`")
        back, mark = (x and Given(x) for x in way)          # something in here may have the same name, and it isn't meant
        undo.append([])
        if not mark or (way, same_way(of)) != last:
            was = ("name", here, f" was{deep}_{i}")
            starts += [("let", here, was[2], None, ("call", here, ("name", here, mark), [lent(g, mark, of)]), None)] if mark else []
            undo[-1].append(("call", here, ("name", here, back), [lent(g, back, of), *[was] * bool(mark)]))
        starts.append(("do", here, whole))
        last = way, same_way(of)
    return "with", at, starts, undo, body


def lent(g, f, e):
    """This place as the function takes it."""
    from generic import plainly
    d = plainly(g.decls.get(f, " "))
    mode = d[3][0][0] if d[0] in ("fn", "pub", "extern") and d[3] else "edit"
    return e if mode == "read" else (mode, e[1], e)


def same_way(e):
    return (*same_way(e[2]), e[3]) if e[0] == "dot" else (e[2],)


def unfilled(e):
    return type(e) is tuple and len(e) == 5 and e[0] == "with" and type(e[2]) is list and not e[3]


def all_filled(g, e, d=None, deep=0):
    if type(e) is not tuple and type(e) is not list:
        return e
    d = d or e
    if unfilled(e):
        from generic import letters
        e, deep = filled(g, e, typed(g, d), deep, d[0] == "fn" and any(letters(g, t, d[1]) for _, _, t in d[3])), deep + 1
    new = [all_filled(g, x, d, deep) if type(x) is tuple or type(x) is list else x for x in e]
    return new if type(e) is list else tuple(new)


class Within:
    """A part of Body."""
    begun = None                                            # the call that a `with` begins with

    def is_begun(self, args):
        """Is this the call that a `with` begins with, and not one in what that is given?"""
        mine = [x[3] if x[0] == "label" else x for x in (*self.begun[3], self.begun[2][2])] if self.begun else ()
        return bool(mine) and all(any(y is x or y is x[2] for y in mine) for x in args)

    def s_undone(self, s):
        """`undone by drop(held)`. Whoever writes that hears of a mistake in it here, and not at each block."""
        from generic import letters, plainly, said
        from program import say
        _, at, back, mark = s
        self.leading(s, self.d[5], "function")
        if facts(self.d[5], "undone")[0] is not s:
            self.fail(at, "one line says how this is undone. If two things are to be done for that, one function can do both")
        g, first, about = self.g, self.d[3][:1], {}         # what each of them looks at, if that is one type
        for f, takes in ((mark, "what this changes"), (back, "what this changes" + ", and how far to go back" * bool(mark))):
            d = g.decls.get(f, " ") if f else None
            any_, d = d and d[0] == "anyfn", plainly(d) if d else None
            if d and d[0] not in ("fn", "pub", "extern"):
                self.fail(at, no_function(g, f) if d[0] not in ("struct", "enum", "type", "const") else f"{said(f)} is no function, and only a function can undo something")
            if d and len(d[3]) != 1 + (f == back and bool(mark)):
                self.fail(at, f"{said(f)} takes {len(d[3])}, and here it is given {takes}" + f". `undone by {said(f)}(held)` also gives it what `held(…)` was before" * (f == back and not mark and len(d[3]) == 2))
            if d and f == back and isinstance(d[4], tuple) and d[4][0] == "or":
                self.fail(at, f"{said(f)} undoes this and can fail, and nobody could look at that where the block ends")
            if d and not any_:
                about[f] = g.type(d[3][0][2], at)
        if not first:
            self.fail(at, "what is undone in here comes first in what this is given")
        mine, its = g.type(first[0][2], at), plainly(g.decls[back])
        lists = lambda *ts: all(isinstance(t, tuple) and t[0] in ("list", "loan", "array") for t in ts)       # one may be lent as the other
        if about.get(back, mine) != mine and not letters(g, first[0][2], at) and not lists(about[back], mine):
            self.fail(at, f"what {back} changes comes first in here: `fn {said(self.d[2])}(edit {its[3][0][1]}: {say(its[3][0][2])}, …)`")
        if mark and about.get(mark, mine) != about.get(back, mine) and not lists(about.get(mark, mine), about.get(back, mine)):
            self.fail(at, f"{said(mark)} looks at {say(about.get(mark, mine))}, and {said(back)} changes {say(about.get(back, mine))}")

    def s_with(self, s):
        _, at, starts, undo, body = s
        if any(x[0] == "wait" for x in nodes(body)):
            self.fail(at, "whoever comes back after a `wait` may never do so, and then nobody undoes this. So nothing waits in here")
        self.path.append(Frame(starts))
        frame, way, undo, ends = self.path[-1], None, list(undo), None
        frame.opens = len(self.out)
        self.put("{")
        for i, x in enumerate(starts):                      # what a later call is given can fail, and then the earlier ones are undone
            if x[0] == "do":
                mine = undo.pop(0)
                way = (mine[0][2][2], starts[i - 1][4][2][2] if len(mine[0][3]) > 1 else None) if mine else way
                self.begun = call = x[2][2] if x[2][0] == "try" else x[2]
                self.is_undone(call, way)
            self.go(starts[:i + 1], i)
            if x[0] == "do":
                frame.undo[:0] = mine
                ends = mine[0] if mine else ends
                frame.kept += [(*x, ends) for x in self.till_end]         # see share.py
                self.begun, self.till_end = None, ()
        self.block(body)
        self.now = at
        if not leaves(body):
            self.let_go(frame)
            self.ends([frame])
        self.put("}")
        self.path.pop()

    def is_undone(self, call, way):
        """Is this the function that says so? Before there were types nobody knew which one `x.f()` is."""
        got = (self.by_dot(call[2]) or (call[2][3],))[0] if call[2][0] == "dot" else call[2][2]
        its = undone_by(self.g, got)
        if not its:
            self.fail(call[1], unsaid(self.g, got))
        if its != way:
            from generic import said
            self.fail(call[1], f"there are several functions {said(call[2][-1])}, and they are undone in different ways. Say which one this is, without the dot")

    def still_undone(self, n, name, at):
        """What a block still has to undo can't go out from in there: it would be gone before that."""
        for call in (call for f in self.path for call in f.undo):
            e = call[3][0]
            while e[0] != "name":
                e = e[2]
            if (x := self.find(e[2])) and any(root == n.root for root, _ in x.places()):
                self.fail(at, f"{name} can't be given away in here, as the block of line {line_in(self.g, call[1])} still has to undo something in it. Leave that block first")

    def undoes(self):
        return any(f.undo for f in self.path)

    def let_go(self, frame):
        """Whoever leaves this block undoes what it began with. With each step it has again what that call was lent, and the others still have theirs."""
        kept = frame.kept
        for call in list(frame.undo):
            self.given_back([x for x in frame.kept if x[0] == "shared" and x[-1] is call])
            frame.kept = [x for x in frame.kept if x[-1] is not call]
            t, _ = self.expr(call)
            if isinstance(t, tuple) and t[0] == "or":
                self.fail(call[1], f"{call[2][2]} undoes this and can fail, and nobody could look at that where the block ends")
        frame.kept = kept

    def mend(self, frames):
        """Whoever leaves these blocks before their end does so from the inside out: each undoes what it began with, and looks if what it changed is whole again. What follows in the text is no part of
        this way. Gives the names that are over on it."""
        frames, path = list(frames), self.path
        if not any(f.undo or f.torn for f in frames):
            return dict(self.over)
        kept = self.orelse, self.lending, self.over, self.now
        shakes, edits = len(self.shakes), len(self.edits)
        self.orelse, self.lending, self.over = None, [], dict(self.over)
        for f in reversed(frames):
            self.path, own = path[:path.index(f) + 1], len(f.own)
            self.let_go(f)
            if f.torn:
                self.whole_again(f.torn)
            for x, t in reversed(f.own[own:]):
                self.drop(x, t)
            del f.own[own:]
        self.path, gone = path, self.over
        self.orelse, self.lending, self.over, self.now = kept
        del self.shakes[shakes:], self.edits[edits:]
        return gone
