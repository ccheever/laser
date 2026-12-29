"""Does anybody count on a record that is not whole for a while? python3 -B tests/torn.py [SEED FILES] [--plant [WORD]]

The random programs of facts.py, with `change x:` around some of their lines. What is in such a block breaks the record, relies on it, leaves the block in every way there is,
and now and then mends it. The two judges are the same: outside of the blocks no plain loop may ever find an element that is not as its record says, and each check that failed in
a run has to be on the list of `stops`. LLP 0068.009."""
import sys
import tempfile
from pathlib import Path

import facts
import proves
from anything import anything
from body import Body
from change import Changes, ChangesShown
from content import Content
from grows import changed, off
from laser import Mistakes, check, program
from laws import library
from stops import Proof
from syntax import Wrong

anything()


class Torn(facts.Facts):
    many, seconds, torn = 14, 10, None

    def statement(self, tab, deep):
        r = self.r
        if self.torn or deep > 2 or r.random() > 0.35:
            if self.torn and r.random() < 0.12:
                return [tab + r.choice(["if c: return 0", f"if {self.number()} < 2: return 1", "if n == 2: break", "if m == 1: continue", "return 0"])]
            return super().statement(tab, deep)
        out, x = [], r.choice(["t", "t", "s", *self.names["Tree"]])
        if r.random() < 0.3:
            p, x = self.tree(), self.fresh("Tree")
            out = [f"{tab}edit {x} = {p}"]
        self.torn = x
        before = r.choice([[], [], [f"{tab}\tedit {self.fresh('Node')} = {x}.nodes[{self.at()}]"]])        # a name that leads into it, from before the block
        out += [y[1:] for y in before]
        names = {t: list(y) for t, y in self.names.items()}
        body = [y for _ in range(r.choice([1, 2, 3, 4])) for y in self.statement(tab + "\t", deep + 1)]
        self.names = names
        fine = [[f"{x}.marks.cut(0)"], [f"for edit y_ in {x}.nodes: y_ = Node(a: NONE, b: 0)"], [f"{x}.nodes.cut(0)"], [f"for edit y_ in {x}.nodes:", "\ty_.a = NONE", "\ty_.b = 0"], [f"{x}.text.cut(0)"], [f"clear(edit {x}.marks[0..<{x}.marks.len])"]]
        mends = [tab + "\t" + y for ys in r.sample(fine, r.choice([0, 1, 2, 3])) for y in ys]
        self.torn = None
        block = [f"{tab}change {x}:", *body, *mends]
        if r.random() < 0.3:
            i = f"i{self.n}_"
            self.n += 1
            block = [f"{tab}for {i} in 0..<n % 3:", *["\t" + y for y in block]]
        return [*out, *block, f"{tab}assert sound(t) and sound(s) and all_sound(w)"]

    def tree(self):
        return self.torn if self.torn and self.r.random() < 0.85 else super().tree()


mends = lambda name: changed(Body, name, ("self.mend(", "len("))
PLANTS = {
    "nobody looks at the end of a block": changed(Changes, "s_change", ("self.mend(", "len(")),
    "nobody looks at a return out of a block": mends("s_return"),
    "nobody looks at a break out of a block": mends("jump"),
    "a proof counts on it in the block": off(Proof, "is_torn", lambda *a: False),
    "a name that leads into it from before still counts": changed(Changes, "reached", ("if p.into and (self.torn() or self.doubted):", "if 0:")),
    "a proof counts on it at the end": changed(ChangesShown, "mend", ('"0", x.was, "content"', '"0", now, "content"')),
    "a guess for a loop counts on it": changed(Content, "saying", ("*(x.t for x in self.torn())", "")),
    "all of it can be handed on": changed(Changes, "reached", ("for x in self.torn() if not step", "for x in () if not step")),
}


def handed_on():
    """Is this refused still?"""
    with tempfile.TemporaryDirectory() as d:
        path = Path(d, "p.lsrr")
        path.write_text("record Node: next: u32\nrecord Ring:\n\tnodes: Node[+]\n\teach n in nodes: n.next < nodes.len\nfn first(r: Ring) -> u32: return r.nodes.len\n"
                        "fn f(edit r: Ring) -> u32:\n\tvar n: u32 = 0\n\tchange r: n = first(r)\n\treturn n\n")
        try:
            g = program(path)
            library(g)
            check(g)
        except (Mistakes, Wrong):
            return []
        return ["a record that is not whole was handed on, and nobody minded"]


def one(job):
    if job[1] and job[0] == 1 and (bad := proves.fixed(job[1], PLANTS, "changed.lsrr") or handed_on()):
        return 1, bad, (0,) * 6
    return proves.one(job, Torn, PLANTS)


if __name__ == "__main__":
    sys.exit(proves.main(PLANTS, one))
