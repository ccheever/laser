"""G11/G12 protocol experiment; deliberately not a translation of the runtime."""

# @ref LLP 0002.002#415-reusable-lifecycle-state-machines--067 — lifecycle safety and eventual retirement are distinct claims

from __future__ import annotations

import argparse
from collections import deque
from dataclasses import asdict, dataclass, replace
import hashlib
import importlib.metadata
import json
from pathlib import Path
import platform
import time


@dataclass(frozen=True)
class State:
    generation: int = 0
    sequence: int = -1
    operation_generation: int = 0
    open: bool = True
    callback: bool = True
    detached: bool = False
    cancelled: bool = False
    active: bool = False
    completed: bool = True
    retired: bool = True
    buffer: bool = False
    token: bool = False
    host_access: bool = False
    fenced: bool = False


class Logic:
    def __init__(self, z3=None):
        self.z3 = z3

    def all(self, *values):
        return self.z3.And(*values) if self.z3 else all(values)

    def not_(self, value):
        return self.z3.Not(value) if self.z3 else not value

    def implies(self, premise, conclusion):
        return self.z3.Implies(premise, conclusion) if self.z3 else not premise or conclusion

    def choose(self, condition, yes, no):
        return self.z3.If(condition, yes, no) if self.z3 else yes if condition else no


def event_names():
    return ("advance_generation", "submit", "cancel", "detach", "host_complete", "retire", "update")


def defects():
    return ("none", "stale_generation", "stale_sequence", "premature_retirement", "detach_release")


def step(state, event, generation, sequence, defect, logic):
    """The concrete enumerator and symbolic obligations share these transitions."""
    s = state
    enabled = True
    published = False
    changes = {}
    if event == "advance_generation":
        enabled = s.open
        changes = {"generation": s.generation + 1}
    elif event == "submit":
        enabled = logic.all(s.open, logic.not_(s.cancelled), logic.not_(s.active))
        changes = dict(active=True, completed=False, retired=False, buffer=True,
                       token=True, host_access=True, fenced=False,
                       operation_generation=s.generation)
    elif event == "cancel":
        enabled = logic.not_(s.cancelled)
        changes = dict(cancelled=True, fenced=logic.choose(s.active, True, s.fenced))
    elif event == "detach":
        enabled = logic.not_(s.detached)
        changes = dict(open=False, callback=False, detached=True, cancelled=True,
                       fenced=logic.choose(s.active, True, s.fenced))
        if defect == "detach_release":
            changes.update(buffer=False, token=False)
    elif event == "host_complete":
        enabled = logic.all(s.active, logic.not_(s.completed))
        changes = dict(completed=True, host_access=False)
    elif event == "retire":
        enabled = s.active if defect == "premature_retirement" else logic.all(s.active, s.completed)
        # Host access ends only at host_complete, never by a local release action.
        changes = dict(active=False, retired=True, buffer=False, token=False)
    elif event == "update":
        enabled = logic.all(generation >= 0, generation <= s.generation, sequence >= 0)
        fresh_generation = True if defect == "stale_generation" else generation == s.generation
        fresh_sequence = True if defect == "stale_sequence" else sequence > s.sequence
        accepted = logic.all(fresh_generation, fresh_sequence)
        published = logic.all(s.open, s.callback, logic.not_(s.cancelled), accepted)
        # apply_update advances the watch even if delivery finds no open listener.
        changes = {"sequence": logic.choose(accepted, sequence, s.sequence)}
    else:
        raise ValueError(event)
    return enabled, replace(s, **changes), published


def targets(s, logic):
    return {
        "G12_host_access_retained": logic.implies(
            s.host_access, logic.all(s.buffer, s.token, logic.not_(s.retired))),
        "detach_removes_callback": logic.implies(s.detached, logic.not_(s.callback)),
        "detached_pending_retained_and_fenced": logic.implies(
            logic.all(s.detached, s.active), logic.all(s.buffer, s.token, s.fenced)),
    }


def invariants(s, logic):
    return {
        "counter_domains": logic.all(s.generation >= 0, s.sequence >= -1,
                                     s.operation_generation >= 0,
                                     s.operation_generation <= s.generation),
        "registration_shape": logic.all(s.callback == s.open,
                                         s.detached == logic.not_(s.open)),
        "detached_is_cancelled": logic.implies(s.detached, s.cancelled),
        "operation_shape": s.retired == logic.not_(s.active),
        "host_access_shape": s.host_access == logic.all(s.active, logic.not_(s.completed)),
        "buffer_lifetime": s.buffer == s.active,
        "token_lifetime": s.token == s.active,
        "cancelled_active_fenced": logic.implies(logic.all(s.active, s.cancelled), s.fenced),
        **targets(s, logic),
    }


def publication_safety(s, generation, sequence, published, logic):
    return logic.implies(published, logic.all(
        generation == s.generation, sequence > s.sequence,
        s.open, s.callback, logic.not_(s.cancelled)))


def replay(parents, state):
    trace = []
    while parents[state] is not None:
        before, action = parents[state]
        trace.append({"event": action, "after": asdict(state)})
        state = before
    return [{"initial": asdict(state)}, *reversed(trace)]


def finite_exploration(max_generation, max_sequence, defect):
    start = time.perf_counter()
    logic = Logic()
    initial = State()
    parents = {initial: None}
    queue = deque([initial])
    transitions = 0
    max_depth = 0
    depths = {initial: 0}
    failure = None
    while queue and failure is None:
        before = queue.popleft()
        for event in event_names():
            inputs = ((g, q) for g in range(before.generation + 1)
                      for q in range(max_sequence + 1)) if event == "update" else [(0, 0)]
            for generation, sequence in inputs:
                enabled, after, published = step(before, event, generation, sequence, defect, logic)
                if not enabled or after.generation > max_generation:
                    continue
                transitions += 1
                action = {"name": event}
                if event == "update":
                    action.update(generation=generation, sequence=sequence, published=published)
                failed = [name for name, holds in invariants(after, logic).items() if not holds]
                if not publication_safety(before, generation, sequence, published, logic):
                    failed.append("G11_publication_freshness")
                if failed:
                    failure = {"failed": failed, "before": asdict(before), "event": action,
                               "after": asdict(after),
                               "trace": [*replay(parents, before),
                                         {"event": action, "after": asdict(after)}]}
                    break
                if after not in parents:
                    parents[after] = (before, action)
                    depths[after] = depths[before] + 1
                    max_depth = max(max_depth, depths[after])
                    queue.append(after)
            if failure:
                break
    return dict(defect=defect, max_generation=max_generation, max_sequence=max_sequence,
                states=len(parents), transitions=transitions, max_shortest_depth=max_depth,
                complete_reachable_graph=failure is None, failure=failure,
                elapsed_seconds=time.perf_counter() - start)


def symbolic_state(z3):
    names = {name: z3.Int(name) if type(value) is int else z3.Bool(name)
             for name, value in asdict(State()).items()}
    return State(**names)


def solver_query(z3, clauses, symbols):
    start = time.perf_counter()
    solver = z3.Solver()
    solver.set(timeout=5000, random_seed=0)
    solver.add(*clauses)
    answer = solver.check()
    result = {"status": str(answer), "elapsed_seconds": time.perf_counter() - start}
    if answer == z3.sat:
        model = solver.model()
        result["counterexample"] = {
            name: str(model.eval(value, model_completion=True)) for name, value in symbols.items()}
    if answer == z3.unknown:
        result["reason"] = solver.reason_unknown()
    return result


def induction(z3, defect, strengthen=True):
    start = time.perf_counter()
    logic = Logic(z3)
    before = symbolic_state(z3)
    generation, sequence = z3.Ints("input_generation input_sequence")
    symbols = {**asdict(before), "input_generation": generation, "input_sequence": sequence}
    predicate = invariants if strengthen else targets
    before_properties = predicate(before, logic)
    premise = logic.all(*before_properties.values())
    base = {name: solver_query(z3, [logic.not_(holds)], {})
            for name, holds in predicate(State(), logic).items()}
    preservation = {}
    publication = {}
    for event in event_names():
        enabled, after, published = step(before, event, generation, sequence, defect, logic)
        preservation[event] = {
            name: solver_query(z3, [premise, enabled, logic.not_(holds)], symbols)
            for name, holds in predicate(after, logic).items()}
        if event == "update":
            publication[event] = solver_query(z3, [premise, enabled, logic.not_(
                publication_safety(before, generation, sequence, published, logic))], symbols)
    queries = [*base.values(), *(v for event in preservation.values() for v in event.values()),
               *publication.values()]
    return dict(defect=defect, strengthened=strengthen, bases=base,
                preservation=preservation, publication=publication, queries=len(queries),
                unsat=sum(q["status"] == "unsat" for q in queries),
                sat=sum(q["status"] == "sat" for q in queries),
                unknown=sum(q["status"] == "unknown" for q in queries),
                elapsed_seconds=time.perf_counter() - start)


def source_hashes(root):
    paths = ("examples/subscription/client.lsr", "examples/subscription/tests.lsr",
             "crates/laser-pilot/src/world.rs", "crates/laser-pilot/src/outcomes.rs",
             "crates/laser-pilot/src/eval/lifecycle_tests.rs", "crates/laser-pilot/src/session.rs")
    return {p: hashlib.sha256((root / p).read_bytes()).hexdigest() for p in paths}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--finite-only", action="store_true")
    parser.add_argument("--output", type=Path,
                        default=Path(__file__).with_name("lifecycle-results.json"))
    args = parser.parse_args()
    start = time.perf_counter()
    cpu_start = time.process_time()
    root = Path(__file__).resolve().parents[2]
    finite = [finite_exploration(g, q, "none") for g, q in ((1, 1), (2, 2), (3, 3), (4, 4))]
    controls = [finite_exploration(2, 2, defect) for defect in defects() if defect != "none"]
    result = dict(experiment="LLP 0002.002 G11/G12", python=platform.python_version(),
                  model_sha256=hashlib.sha256(Path(__file__).read_bytes()).hexdigest(),
                  source_sha256=source_hashes(root), finite=finite, finite_controls=controls,
                  proof_scope="Abstract one-watch/one-registration/one-operation protocol only",
                  trust="Python model/VC generation and pinned Z3; no independently checked certificate",
                  liveness_claim=False, induction=None)
    success = all(r["failure"] is None for r in finite) and all(r["failure"] for r in controls)
    if not args.finite_only:
        import z3
        version = importlib.metadata.version("z3-solver")
        if version != "4.15.3.0":
            raise RuntimeError(f"Expected z3-solver 4.15.3.0, got {version}")
        weak = induction(z3, "none", strengthen=False)
        proved = induction(z3, "none")
        bad = [induction(z3, defect) for defect in defects() if defect != "none"]
        result["induction"] = dict(z3_solver_package=version, z3=z3.get_version_string(),
                                   target_only=weak, strengthened=proved, controls=bad)
        success = success and weak["sat"] > 0 and proved["sat"] == proved["unknown"] == 0
        success = success and all(r["sat"] > 0 and r["unknown"] == 0 for r in bad)
    result["elapsed_seconds"] = time.perf_counter() - start
    result["cpu_seconds"] = time.process_time() - cpu_start
    result["expected_results_observed"] = bool(success)
    args.output.write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps({"output": str(args.output), "expected_results_observed": bool(success),
                      "finite": [{k: r[k] for k in ("max_generation", "max_sequence", "states", "transitions")}
                                 for r in finite],
                      "induction": None if args.finite_only else
                      {k: result["induction"]["strengthened"][k] for k in ("queries", "unsat", "sat", "unknown")},
                      "elapsed_seconds": result["elapsed_seconds"]}, indent=2))
    return 0 if success else 1


if __name__ == "__main__":
    raise SystemExit(main())
