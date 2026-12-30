"""Compare plain Laser bodies without invoking a prover or changing a build."""
from argparse import ArgumentParser
from collections import defaultdict, deque
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "r"))
import laser
from body import Body
from syntax import Wrong, nodes


# @ref LLP 0068.036.004#revision-after-the-survey — keep the resolved edge and the source of the call.
class RecordingBody(Body):
    def enter(self, g, d, params, texts, lent, at):
        result = super().enter(g, d, params, texts, lent, at)
        if g is self.g and d[0] in ("fn", "pub"):
            g.sites[self.d[2]].setdefault(d[2], g.where(at))
        return result


class Plain(laser.Program):
    def body(self, d):
        return RecordingBody(self, d)


def collect(path):
    if not path.is_file():
        raise FileNotFoundError(path)
    g = Plain(path)
    laser.check(g)
    g.sites = defaultdict(dict)
    laser.library(g, start=g.fns("fn", "pub"), quick=False)
    laser.check(g)
    loops = defaultdict(list)
    for d in g.fns("fn", "pub"):
        for n in nodes(d[5]):
            if n[0] in ("while", "for"):
                loops[d[2], n[0]].append(g.where(n[1]))
    return g.sites, loops


def return_path(graph, start, end):
    via = {start: None}
    todo = deque([start])
    while todo:
        here = todo.popleft()
        if here == end:
            way = []
            while here is not None:
                way.append(here)
                here = via[here]
            return way[::-1]
        for name in graph.get(here, ()):
            if name not in via:
                via[name] = here
                todo.append(name)
    return []


def changes(old, new):
    before, fewer = collect(old)
    after, more = collect(new)
    for source in sorted(after):
        for target, site in sorted(after[source].items()):
            if target in before.get(source, {}):
                continue
            path = return_path(after, target, source)
            if path:
                yield f"{site}: new call in a cycle: " + " -> ".join([source, *path])
    for (name, kind), sites in sorted(more.items()):
        n = len(fewer.get((name, kind), ()))
        if len(sites) > n:
            yield f"{name}: {kind} count {n} -> {len(sites)}. Current sites: " + ", ".join(sites)


if __name__ == "__main__":
    p = ArgumentParser(description=__doc__)
    p.add_argument("old", type=Path)
    p.add_argument("new", type=Path)
    args = p.parse_args()
    try:
        for result in changes(args.old.resolve(), args.new.resolve()):
            print(laser.said(result))
    except (OSError, Wrong, laser.Mistakes, RecursionError) as e:
        p.exit(2, f"comparison unavailable: {e}\n")
    print("Plain bodies only. Compared direct edges by function name and loop counts by kind. "
          "No progress claim. Run laser.py stops on the affected function.")
