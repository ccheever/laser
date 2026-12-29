"""A block in which a record may be for a while what its facts forbid: `change d:`. LLP 0068.009#a-record-that-is-not-whole-for-a-while.

Two lists that lead to each other can't both be right after each step. So nothing looks at the facts of this one record in the block, and nothing counts on them either.
They have to be true again wherever the block is left: at its end, and at each `return`, `try`, `break` and `continue` that leads out. In the block the record is only the way to
its parts, because whoever is given all of it, or gets a copy, would count on it. All other checks stay, and so do the facts of the records in it and around it."""
from each import Into, facts_of
from names import EACH, Frame, along, even, meet, nodes
from program import number, say


class Torn:
    """The record that such a block is about: its type, where it is, C for it, and what it is called."""

    def __init__(self, p, record, name):
        self.t, self.root, self.way, self.c, self.record, self.name = p.t, p.root, p.way, p.c, record, name

    def is_at(self, t, root, way, c):
        """Is this place the record? No, yes, or perhaps."""
        if t != self.t or root != self.root or len(even(way)) != len(even(self.way)) or not along(way, self.way):
            return "no"
        return "yes" if c == self.c or meet(way, self.way) == "yes" else "perhaps"


class Changes:
    """A part of Body."""

    doubted = ()                                            # types of records that may be torn where this is worked out: see content.py
    on_way = False                                          # is the next place only the way to a part of it?

    def torn(self):
        return [f.torn for f in self.path if f.torn]

    def is_torn(self, t, root, way, c, at):
        """Does it say nothing of its elements now?"""
        if t in self.doubted:
            return True
        for x in self.torn():
            how = x.is_at(t, root, way, c)
            if how == "perhaps":
                self.fail(at, f"this may be {x.name}, which is being changed here, or another {say(t)}. Nobody knows, so say {x.name} if it is the one, or do this after the block")
            if how == "yes":
                return True
        return False

    def reached(self, p, at, step):
        """This place is used: all of it, or as a `step` on the way to a part."""
        for x in self.torn() if not step and not number(p.t) and p.t != "bool" else ():
            for root, way in p.places():
                if root == x.root and len(even(way)) <= len(even(x.way)) and along(way, x.way):
                    self.fail(at, f"{x.name} is being changed here, so what it says of its elements may not be true. Use a part of it, or do this after the block")
        if p.into and (self.torn() or self.doubted):
            still = tuple(x for x in p.into if not self.is_torn(x.t, x.root, x.way, x.c, at))
            if len(still) < len(p.into):
                p = self.same_place(p)
                p.into = still
        return p

    def same_place(self, p):
        """The same place, to say something else of it."""
        q = p.step(p.t, p.c, "")
        q.way, q.more = p.way, p.more
        return q

    def s_change(self, s):
        _, at, e, body = s
        p, name = self.place(e), e[2]
        if not facts_of(self.g, p.t):
            self.fail(at, f"{say(p.t)} says nothing of its elements, so it can be changed as it is")
        if p.mode not in ("var", "edit"):
            self.fail(at, "this may not change")
        if any(x[0] == "wait" for x in nodes(body)):
            self.fail(at, "nobody may see it before it is whole again, so nothing waits in here")
        self.path.append(Frame([]))
        self.put("{")
        self.path[-1].torn = Torn(p, self.record_at(p), name)
        self.tear(self.path[-1].torn)
        self.block(body)
        self.now = at
        self.mend(self.path[-1:])
        self.put("}")
        self.path.pop()

    def tear(self, x):
        """From here on. A run has nothing to do for that."""

    def whole_again(self, x):
        """Whoever leaves such a block looks if what it changed is whole again: see `mend` in within.py."""
        for j, f in enumerate(facts_of(self.g, x.t)):
            self.look_at(x.t, x.record, j, f)


class ChangesShown:
    """The same for a proof, which knows that it was whole before."""

    def same_place(self, p):
        q = self.like(super().same_place(p), p)
        q.put = p.put
        return q

    def tear(self, x):
        x.was = self.hold(x.t, x.record)
        for name in dict.fromkeys(f.list for f in facts_of(self.g, x.t)):
            self.tell(Into(x, x.was, name))

    def whole_again(self, x):
        now = self.hold(x.t, x.record)
        for j, f in enumerate(facts_of(self.g, x.t)):
            self.put(f"//EACH {self.code(EACH, self.now)[3:-1]}")  # so this is asked with what is known of single elements
            self.look_at(x.t, now, j, f, "0", x.was, "content")
