"""Opt-in local partial-correctness questions, separate from total-correctness results."""
import time

import stops
from generic import Given, meant_in, plainly, said
from laws import look_at_all
from names import KINDS, MEMORY, ends_with
from program import all_called, calls_of, waits
from telling import open_check


class Proof(stops.Proof):
    def fact(self, s, act):
        # Erased logic must not acquire a value from a computation that need not return.
        # Function-typed parameters specialize to Given names before a runtime body is generated.
        # Runtime function values are rejected by the front end; the callback-boundary regression pins this restriction.
        direct, values = all_called(s[2])
        targets = direct | {n for n in values if isinstance(n, Given) or not self.find(n)}
        todo, seen = list(meant_in(self.g, targets)), set()
        while todo:
            name = todo.pop()
            if name in seen:
                continue
            seen.add(name)
            d = plainly(self.g.decls[name])
            if d[0] not in ("fn", "pub", "extern"):
                continue
            if (d[0] == "extern" or name in self.g.raw or stops.loops(d[5]) or waits(d[5]) or ends_with(d)
                    or self.g.comes_back(name) or any(mode != "read" for mode, _, _ in d[3])):
                self.fail(s[1], f"safety does not support an erased fact calling {said(name)}: its total logical evaluation is not established")
            todo += list(meant_in(self.g, calls_of(d, self.g.decls)))
        return super().fact(s, act)


class Model(stops.Model):
    # @ref LLP 0068.034.000#trial — no rank evidence or progress-dependent path pruning.
    partial = True

    def __init__(self, *args):
        super().__init__(*args)
        self.proof_edges = {}

    def body(self, d):
        return self.laws.get(d[2], Proof)(self, d)


def query(cbmc, text, seconds):
    """No disk proof result is read or written by this mode."""
    return stops.answer(cbmc, text, seconds), False


def local(x, d):
    """Retained obligations and unknowns; never reinterpret a total-correctness result."""
    name = d[2]
    problems = []
    if x.stack.get(name, 0) > stops.THREAD:
        problems.append(f"measured stack exceeds {stops.THREAD >> 10} KB")
    if name not in x.asked:
        return problems + [x.told.get(name, "the question could not be generated")]
    answer = x.got.get(name)
    if not isinstance(answer, dict):
        return problems + [answer or f"no answer in {x.seconds:g} s"]
    checks = list(answer["open"])
    if not stops.ends(x.g, name, x.got):
        checks += answer["again"]
    for code, *more in checks:
        code = int(code)
        where = x.g.where(code & 0xffffff)
        detail = open_check(d, code) if [str(code), *more] in answer["open"] else KINDS[code >> 24] + f" within {stops.DEEP} calls"
        if code >> 24 == MEMORY:
            detail = "allocation can fail"
        problems.append(f"{where}: {detail}")
    if answer.get("late"):
        problems.append("some retained obligations had no answer in time")
    return problems


def report(tool, path, only, names, seconds, keep=None):
    if not tool.CBMC:
        raise tool.Mistakes("this takes the prover that comes with Kani: cargo install kani-verifier")
    if seconds <= 0:
        raise tool.Mistakes("--seconds must be positive for safety")
    checked = tool.program(path)
    look_at_all(checked)
    tool.check(checked)
    only = tool.one_of(checked, only)
    missing = set(only) - {d[2] for d in checked.fns("fn", "pub")}
    if missing:
        raise tool.Mistakes(f"there is no function {', '.join(sorted(missing))}")
    x = stops.look(tool.CBMC, path, only, names, seconds, keep=keep,
                   room=lambda: tool.room(path), model=Model, query=query)
    if not x.fns:
        raise tool.Mistakes("no functions selected for safety")
    print("Local partial-correctness obligations only; termination is not established.")
    print("Reachability unknown: this mode establishes no executed entry or dispatch path.")
    print("Results assume callees return as specified and foreign implementations honor their contracts.")
    if x.g.raw or x.g.devices:
        print("Raw instruction and device behavior remains assumed.")
    closed = 0
    for d in x.fns:
        problems = local(x, d)
        label = "open or unknown" if problems else "local safety obligations closed"
        print(f"{x.g.where(d[1])} {said(d[2])}: {label}")
        for problem in problems:
            print(f"    {problem}")
        opaque = sorted(n for n, visible in x.g.proof_edges.get(d[2], {}).items() if not visible)
        if opaque:
            print("    assumes callee summaries: " + ", ".join(map(said, opaque)))
        if d[2] not in x.stack:
            print("    physical stack bound unknown for this local function")
        closed += not problems
    print(f"{closed} of {len(x.fns)} local safety questions closed ({time.perf_counter() - x.start:.1f} s).")
    print("This is not a whole-program or optimized-executable safety certificate; no total-correctness result was changed.")
    return int(closed != len(x.fns))
