"""LLP 0049.017.013.001. Compare an independent layout with a checked K caller."""
from dataclasses import dataclass

class Refusal(ValueError):
    pass


def require(test, why):
    if not test:
        raise Refusal(why)


# Numbers of operands and outgoing edges, respectively.
SHAPE = {"call": (4, 1), "copy": (2, 1), "branch": (1, 2), "return": (1, 0)}


@dataclass(frozen=True)
class Node:
    op: str
    fields: tuple
    edges: tuple


def nodes(lines):
    rows = [line.split() for line in lines if line.strip()]
    require(0 < len(rows) <= 512, "graph size")
    labels = {r[0]: i for i, r in enumerate(rows)}
    require(len(labels) == len(rows), "duplicate label")
    result = []
    for row in rows:
        require(len(row) >= 2 and row[1] in SHAPE, "instruction")
        count, fan = SHAPE[row[1]]
        require(len(row) == 2 + count + fan, "operands")
        targets = row[2+count:]
        require(all(x in labels for x in targets), "missing edge")
        result.append(Node(row[1], tuple(row[2:2+count]), tuple(labels[t] for t in targets)))
    return result


def pair(source, plan):
    require(len(source) == len(plan), "node count")
    pending = [(len(source)-1, 0)]
    image, used = {}, set()
    while pending:
        i, j = pending.pop()
        if i in image:
            require(image[i] == j, "inconsistent join")
            continue
        require(j not in used, "aliased blocks")
        image[i] = j
        used.add(j)
        a, b = source[i], plan[j]
        require(all(k < i for k in a.edges), "nondecreasing edge")
        require(a.op == b.op and a.fields == b.fields, "different operation or argument")
        pending.extend(zip(a.edges, b.edges))
    require(len(image) == len(plan), "unreachable node")
    return [image[i] for i in range(len(plan))]


class Graph:
    def __init__(self, projected, authored):
        rows = projected.splitlines()
        self.params = [tuple(r.split()) for r in rows if r.startswith(("word ", "region "))]
        self.regions = [x for k, x in self.params if k == "region"]
        self.inputs = [x for k, x in self.params if k == "word"]
        self.leaves = [r.split()[1] for r in rows if r.startswith("leaf ")]
        require(self.leaves and len(self.leaves) <= 8, "helper count")
        self.source = nodes(r for r in rows if r[0].isdigit())
        self.physical = nodes(authored.splitlines())
        self.layout = pair(self.source, self.physical)
        self.words = self.inputs.copy()
        self.validate()
        self.bind(self.leaves)

    def validate(self):
        # Descending rank is a topological order. Accumulate facts on
        # every incoming edge before using the first word at a join.
        state = {len(self.source)-1: set(self.inputs)}
        called = set()
        for i in reversed(range(len(self.source))):
            live = state[i].copy()
            node = self.source[i]
            args = node.fields
            require(args[-1] in live, "undefined word on incoming edge")
            if node.op == "call":
                require(args[1] in self.leaves and args[2] in self.regions, "callee or permission")
                called.add(args[1])
            if node.op in ("call", "copy"):
                require(args[0] not in self.regions, "word overlaps a region")
                live.add(args[0])
                if args[0] not in self.words:
                    self.words.append(args[0])
            for target in node.edges:
                state[target] = state.get(target, live) & live
        require(called == set(self.leaves), "unused helper")

    def bind(self, catalog):
        require(set(self.leaves) <= set(catalog), "missing leaf")
        self.slots = {x: list(catalog).index(x) for x in self.leaves}

    def encode(self, node):
        f = node.fields
        if node.op == "call":
            args = [self.words.index(f[0]), self.slots[f[1]],
                    self.regions.index(f[2]), self.words.index(f[3])]
        else:
            args = [self.words.index(x) for x in f]
        return [*args, *node.edges]

    def lean(self, code):
        return "[" + ",\n ".join("." + ("finish" if n.op == "return" else n.op) + " " +
                                 " ".join(map(str, self.encode(n))) for n in code) + "]"

    def proof(self):
        return f"""def source : List Node := {self.lean(self.source)}
def plan : List Node := {self.lean(self.physical)}
def placement : List Nat := {self.layout}
theorem accepts : valid source plan placement 0 = true := by decide +kernel
theorem verified (extent : Nat → Word) (high : High) (s : State) :
    Agrees catalog (run catalog extent high false source source.length (source.length-1) s)
      (run catalog extent high true plan source.length 0 s) :=
  application source plan placement 0 accepts catalog extent high s
#print axioms verified
"""

    def negative(self):
        # Change every physical edge individually. The independent plan
        # must still agree on both paths, even for unexecuted arms.
        from dataclasses import replace
        checked = 0
        for i, row in enumerate(self.physical):
            bad = []
            for j, dst in enumerate(row.edges):
                edges = list(row.edges)
                edges[j] = (dst+1) % len(self.physical)
                bad.append(replace(row, edges=tuple(edges)))
            for j in range(len(row.fields)):
                fields = list(row.fields)
                fields[j] = "wrong"
                bad.append(replace(row, fields=tuple(fields)))
            for change in bad:
                other = self.physical.copy()
                other[i] = change
                try:
                    pair(self.source, other)
                except Refusal:
                    checked += 1
                else:
                    raise Refusal("accepted a changed argument or edge")
        return checked
