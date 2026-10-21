#!/usr/bin/env python3
"""Explicit-summary index surrogate; no Fire parser/compiler or third-party code."""
from __future__ import annotations

import argparse
from collections import deque
from dataclasses import dataclass, replace
import gc
import hashlib
import json
import os
import threading
import time
from types import MappingProxyType
import weakref


def digest(value):
    return hashlib.sha256(json.dumps(value, sort_keys=True, separators=(",", ":")).encode()).hexdigest()


@dataclass(frozen=True)
class Module:
    declarations: tuple
    imports: tuple
    body: bytes
    valid: bool = True
    generator: bytes = b""
    generation_ok: bool = True

    def identity(self):
        return [list(self.declarations), list(self.imports), self.body.hex(),
                self.valid, self.generator.hex(), self.generation_ok]


@dataclass(frozen=True)
class Snapshot:
    generation: int
    modules: object

    def identity(self):
        return digest([[name, item.identity()] for name, item in sorted(self.modules.items())])


class SnapshotRegistry:
    def __init__(self):
        self.references = []

    def capture(self, generation, modules):
        # Copy the map; its immutable values own all captured bytes/summary tuples.
        snapshot = Snapshot(generation, MappingProxyType(dict(modules)))
        self.references.append(weakref.ref(snapshot))
        return snapshot

    def counts(self):
        live = [ref() for ref in self.references if ref() is not None]
        return {"retained_snapshots": len(live),
                "snapshot_map_items": sum(len(s.modules) for s in live),
                "distinct_retained_module_summaries": len({id(m) for s in live for m in s.modules.values()})}


@dataclass(frozen=True)
class Answer:
    generation: int
    facts: tuple
    diagnostics: tuple

    def value(self):
        return [self.facts, self.diagnostics]

    def wire(self):
        return [self.generation, self.facts, self.diagnostics]


def oracle(snapshot, root):
    """Fresh BFS plus Kahn cycle check. No candidate memo, stamps, or DFS state."""
    pending = deque([root])
    seen, facts, diagnostics, adjacency = set(), set(), set(), {}
    while pending:
        name = pending.popleft()
        if name in seen:
            continue
        seen.add(name)
        source = snapshot.modules.get(name)
        if source is None:
            diagnostics.add((name, "missing"))
            continue
        if not source.valid:
            diagnostics.add((name, "invalid-summary"))
            continue
        if not source.generation_ok:
            diagnostics.add((name, "generation-failed"))
            continue
        for declaration in source.declarations:
            facts.add((name, declaration, source.generator.hex()))
        adjacency[name] = source.imports
        pending.extend(source.imports)

    # Remove zero-incoming vertices; remaining edges imply a reachable cycle.
    incoming = {name: 0 for name in adjacency}
    for imports in adjacency.values():
        for dependency in imports:
            if dependency in incoming:
                incoming[dependency] += 1
    ready = deque(name for name, count in incoming.items() if count == 0)
    removed = 0
    while ready:
        name = ready.popleft()
        removed += 1
        for dependency in adjacency[name]:
            if dependency in incoming:
                incoming[dependency] -= 1
                if incoming[dependency] == 0:
                    ready.append(dependency)
    if removed != len(adjacency):
        diagnostics.add((root, "cycle-reachable"))
    return Answer(snapshot.generation, tuple(sorted(facts)), tuple(sorted(diagnostics)))


class Cancelled(Exception):
    pass


class Token:
    def __init__(self, cancel_at=None):
        self.checkpoints = 0
        self.cancel_at = cancel_at

    def check(self):
        self.checkpoints += 1
        if self.checkpoints == self.cancel_at:
            raise Cancelled()


@dataclass(frozen=True)
class Memo:
    dependencies: tuple
    facts: tuple
    diagnostics: tuple


class Index:
    def __init__(self, snapshot, variant="candidate"):
        self.current = snapshot
        self.variant = variant
        self.memo = {}
        self.latest = {}
        self.recomputed = 0
        self.reused = 0
        self.checkpoints = 0
        self.lock = threading.Lock()

    def advance(self, snapshot):
        with self.lock:
            assert snapshot.generation > self.current.generation
            self.current = snapshot

    def stamp(self, module):
        if module is None:
            return None
        producer = b"" if self.variant == "omit-generator-identity" else module.generator
        # @ref LLP 0001.003#41-units-and-keys — bodies are not declaration dependencies.
        return (module.declarations, module.imports, module.valid, producer, module.generation_ok)

    def prepare(self, snapshot, root, token):
        old = self.memo.get(root)
        if old is not None:
            valid = True
            for name, stamp in old.dependencies:
                token.check()
                if self.stamp(snapshot.modules.get(name)) != stamp:
                    valid = False
                    break
            if valid:
                self.reused += 1
                return old
        self.recomputed += 1
        dependencies, facts, diagnostics = {}, set(), set()
        visiting, visited = set(), set()
        # A self-recursive nested function forms a closure cycle that keeps this
        # snapshot alive until cyclic GC. Explicit enter/exit frames preserve DFS
        # ordering without owning any reference back to the traversal itself.
        pending = [(root, False)]
        try:
            while pending:
                name, exiting = pending.pop()
                if exiting:
                    visiting.remove(name)
                    continue
                token.check()
                if name in visiting:
                    diagnostics.add((root, "cycle-reachable"))
                    continue
                if name in visited:
                    continue
                source = snapshot.modules.get(name)
                if source is not None or self.variant != "omit-negative-dependencies":
                    dependencies[name] = self.stamp(source)
                visited.add(name)
                if source is None:
                    diagnostics.add((name, "missing"))
                    continue
                if not source.valid:
                    diagnostics.add((name, "invalid-summary"))
                    continue
                if not source.generation_ok:
                    diagnostics.add((name, "generation-failed"))
                    continue
                facts.update((name, declaration, source.generator.hex()) for declaration in source.declarations)
                visiting.add(name)
                pending.append((name, True))
                pending.extend((dependency, False) for dependency in reversed(source.imports))
        except Cancelled:
            if self.variant == "publish-cancelled-prefix":
                # The deliberate bug promotes discovered facts before completion.
                self.memo[root] = Memo(tuple(sorted(dependencies.items())),
                                       tuple(sorted(facts)), tuple(sorted(diagnostics)))
            raise
        return Memo(tuple(sorted(dependencies.items())), tuple(sorted(facts)), tuple(sorted(diagnostics)))

    def publish(self, snapshot, root, memo):
        with self.lock:
            # @ref LLP 0001.003#23-queries — a result names the snapshot actually observed.
            if snapshot.generation != self.current.generation and self.variant != "accept-stale-completion":
                return "stale", None
            self.memo[root] = memo
            answer = Answer(snapshot.generation, memo.facts, memo.diagnostics)
            self.latest[root] = answer
            return "complete", answer

    def query(self, root, token=None):
        token = token or Token()
        snapshot = self.current
        try:
            memo = self.prepare(snapshot, root, token)
            return self.publish(snapshot, root, memo)
        except Cancelled:
            return "cancelled", None
        finally:
            self.checkpoints += token.checkpoints

    def counts(self):
        return {"recomputed": self.recomputed, "reused": self.reused,
                "cancellation_checkpoints": self.checkpoints,
                "memo_nodes": len(self.memo),
                "dependency_edges": sum(len(m.dependencies) for m in self.memo.values()),
                "retained_memo_facts": sum(len(m.facts) for m in self.memo.values())}


def fixture():
    modules = {}
    for number in range(1000):
        name = "m%04d" % number
        # One hundred 10-module components keep closure sizes transparent.
        imports = () if number % 10 == 0 else ("m%04d" % (number - 1),)
        if number == 19:
            imports += ("future",)
        modules[name] = Module(("symbol_%04d:v1" % number,), imports, b"body-v1")
    modules["m0999"] = replace(modules["m0999"], generator=b"tool-v1|args=A|env=E",
                               declarations=("captured-output-A",))
    return modules


def mismatch(root, expected, actual):
    if actual is None:
        return {"root": root, "expected": expected.wire(), "actual": None}
    return {"root": root, "expected_generation": expected.generation,
            "actual_generation": actual.generation,
            "missing_facts": sorted(set(expected.facts) - set(actual.facts)),
            "extra_facts": sorted(set(actual.facts) - set(expected.facts)),
            "expected_diagnostics": expected.diagnostics,
            "actual_diagnostics": actual.diagnostics}


def compare_all(index, registry, name, extra=None):
    before = index.counts()
    actual = {}
    start = time.perf_counter_ns()
    for root in sorted(index.current.modules):
        _, actual[root] = index.query(root)
    candidate_ns = time.perf_counter_ns() - start
    start = time.perf_counter_ns()
    expected = {root: oracle(index.current, root) for root in sorted(index.current.modules)}
    oracle_ns = time.perf_counter_ns() - start
    errors = [mismatch(root, expected[root], actual[root]) for root in expected if expected[root] != actual[root]]
    after = index.counts()
    observation = {"case": name, "generation": index.current.generation,
                   "input_identity_sha256": index.current.identity(),
                   "queries": len(expected), "mismatches": len(errors),
                   "counterexamples": errors[:3],
                   "expected": {"answers_sha256": digest([expected[r].wire() for r in expected])},
                   "actual": {"answers_sha256": digest([actual[r].wire() for r in actual])},
                   "recomputed": after["recomputed"] - before["recomputed"],
                   "reused": after["reused"] - before["reused"],
                   "cancellation_checkpoints": after["cancellation_checkpoints"] - before["cancellation_checkpoints"],
                   "candidate_ns": candidate_ns, "fresh_oracle_ns": oracle_ns,
                   "retained": {**registry.counts(), **{k: v for k, v in after.items()
                                 if k not in ("recomputed", "reused", "cancellation_checkpoints")}}}
    if extra:
        observation.update(extra)
    return observation


def run(variant):
    started = time.perf_counter_ns()
    registry = SnapshotRegistry()
    world = fixture()
    index = Index(registry.capture(1, world), variant)
    fixture_identity = index.current.identity()
    cases, invariant_failures = [], []

    def check(condition, description):
        if not condition:
            invariant_failures.append(description)

    def edit(name, updates):
        for key, value in updates.items():
            if value is None:
                world.pop(key, None)
            else:
                world[key] = value
        index.advance(registry.capture(index.current.generation + 1, world))
        observation = compare_all(index, registry, name)
        cases.append(observation)
        return observation

    start = time.perf_counter_ns()
    status, first = index.query("m0009")
    first_ns = time.perf_counter_ns() - start
    check(status == "complete" and first == oracle(index.current, "m0009"), "first query equals fresh oracle")
    cases.append(compare_all(index, registry, "initial", {"first_useful_query_ns": first_ns}))

    body = edit("body-only-edit", {"m0004": replace(world["m0004"], body=b"body-v2")})
    check(body["recomputed"] == 0 and body["reused"] == 1000, "body edit reuses all declaration answers")
    changed = edit("interface-edit", {"m0004": replace(world["m0004"], declarations=("symbol_0004:v2",))})
    check(changed["recomputed"] == 6 and changed["reused"] == 994, "interface edit invalidates exact six reachable roots")
    edit("missing-module-created", {"future": Module(("new_symbol",), (), b"created")})
    saved = world["m0004"]
    edit("module-deleted", {"m0004": None})
    edit("module-recreated", {"m0004": saved})

    edit("generator-identity-changed-same-output", {"m0999": replace(world["m0999"], generator=b"tool-v2|args=A|env=E")})
    mutable_output = bytearray(b"captured-output-B")
    captured = bytes(mutable_output)
    old_snapshot = index.current
    old_identity = old_snapshot.identity()
    edit("generator-output-captured", {"m0999": replace(world["m0999"], declarations=(captured.decode(),), body=captured)})
    captured_snapshot = index.current
    captured_identity = captured_snapshot.identity()
    mutable_output[:] = b"external-mutated!"
    cases.append(compare_all(index, registry, "external-buffer-mutation-after-capture"))
    check(old_snapshot.identity() == old_identity and captured_snapshot.identity() == captured_identity,
          "external mutation cannot alter captured snapshots")
    check(oracle(captured_snapshot, "m0999").facts != oracle(old_snapshot, "m0999").facts,
          "captured output edit changes fresh oracle values")
    del old_snapshot, captured_snapshot
    edit("generator-failed", {"m0999": replace(world["m0999"], generation_ok=False)})
    edit("generator-recovered", {"m0999": replace(world["m0999"], generation_ok=True)})

    undo_module = world["m0024"]
    undo_before = oracle(index.current, "m0029")
    edit("edit-before-undo", {"m0024": replace(undo_module, declarations=("temporary",))})
    edit("undo-new-generation", {"m0024": undo_module})
    undo_after = index.query("m0029")[1]
    check(undo_after.value() == undo_before.value() and undo_after.generation > undo_before.generation,
          "undo restores values but cannot reuse revision identity")
    cases[-1]["undo"] = {"before_generation": undo_before.generation,
                          "after_generation": undo_after.generation,
                          "before_value_sha256": digest(undo_before.value()),
                          "after_value_sha256": digest(undo_after.value())}

    edit("reachable-cycle", {"m0030": replace(world["m0030"], imports=("m0034",))})
    edit("invalid-summary-unrelated-facts-survive", {"m0044": replace(world["m0044"], valid=False)})
    check(index.query("m0059")[1] == oracle(index.current, "m0059") and
          bool(index.query("m0059")[1].facts), "unrelated facts remain queryable after invalid input")

    # A fresh index guarantees cancellation happens inside discovery, after root
    # and two dependencies have been observed. Recovery query uses the same input.
    cancelled_index = Index(index.current, variant)
    token = Token(cancel_at=4)
    outcome, answer = cancelled_index.query("m0069", token)
    memo_after_cancel = len(cancelled_index.memo)
    check(outcome == "cancelled" and answer is None and token.checkpoints == 4,
          "discovery cancellation returns typed outcome at scheduled checkpoint")
    cancellation = compare_all(cancelled_index, registry, "cancel-inside-discovery-then-query", {
        "cancelled_query": {"expected": "cancelled", "actual": outcome,
                            "checkpoint": token.checkpoints,
                            "expected_memos_after_cancel": 0,
                            "actual_memos_after_cancel": memo_after_cancel}})
    cases.append(cancellation)
    check(memo_after_cancel == 0, "cancelled discovery publishes no partial memo")
    edit("body-edit-after-cancel", {"m0064": replace(world["m0064"], body=b"post-cancel")})
    cancellation["before_cancelled_owner_advance"] = registry.counts()
    cancelled_index.advance(index.current)
    cancellation["after_cancelled_owner_advance"] = registry.counts()
    check(registry.counts()["retained_snapshots"] == 1,
          "cancelled discovery retains no old snapshot after its owner advances")
    del cancelled_index

    # @ref LLP 0003.043#assessment-of-current-laser-proposals — CPU discovery needs explicit checks.
    # The worker owns a snapshot until it retires. Two Events impose exact order;
    # no timeout/sleep determines which revision wins.
    def scheduled_worker(name, edits, values_restored=False):
        prepared, release = threading.Event(), threading.Event()
        worker_result = {}
        worker_snapshot = index.current
        before_value = oracle(worker_snapshot, "m0079").value()

        def worker():
            worker_token = Token()
            try:
                staged = index.prepare(worker_snapshot, "m0079", worker_token)
                worker_result["prepared_generation"] = worker_snapshot.generation
                prepared.set()
                release.wait()
                worker_result["outcome"], _ = index.publish(worker_snapshot, "m0079", staged)
                worker_result["checkpoints"] = worker_token.checkpoints
            except BaseException as error:
                worker_result["error"] = repr(error)
                prepared.set()

        thread = threading.Thread(target=worker, name="revision-query")
        thread.start()
        prepared.wait()
        try:
            for edit_name, updates in edits:
                edit(edit_name, updates)
            pinned_retention = registry.counts()
        finally:
            release.set()
            thread.join()
        latest = index.latest["m0079"]
        expected_latest = oracle(index.current, "m0079")
        if values_restored:
            check(before_value == expected_latest.value(), "worker edit/undo restores current oracle values")
        counterexample = [] if latest == expected_latest else [mismatch("m0079", expected_latest, latest)]
        cases.append({"case": name, "generation": index.current.generation,
                      "schedule": ["old-query-prepared"] + [n for n, _ in edits] + ["old-worker-released"],
                      "worker": worker_result, "mismatches": len(counterexample), "counterexamples": counterexample,
                      "worker_blocked_retention": pinned_retention,
                      "values_restored": values_restored,
                      "before_value_sha256": digest(before_value),
                      "current_value_sha256": digest(expected_latest.value()),
                      "expected": {"latest_answer": expected_latest.wire(), "worker_outcome": "stale"},
                      "actual": {"latest_answer": latest.wire(), "worker_outcome": worker_result.get("outcome")}})
        check("error" not in worker_result, "worker completed without exception")
        check(worker_result.get("outcome") == "stale", "old worker cannot publish as a current response")
        del worker_snapshot, thread, worker
        cases.append(compare_all(index, registry, name + "-after-retirement"))
        check(registry.counts()["retained_snapshots"] == 1, "retired worker releases old snapshot")

    scheduled_worker("stale-worker-completion", [(
        "newer-edit-while-old-worker-pinned",
        {"m0074": replace(world["m0074"], declarations=("newer-interface",))})])
    saved_worker_module = world["m0074"]
    scheduled_worker("stale-completion-after-edit-undo", [(
        "worker-pinned-intervening-edit",
        {"m0074": replace(saved_worker_module, declarations=("intervening-interface",))}), (
        "worker-pinned-undo-new-generation", {"m0074": saved_worker_module})], values_restored=True)

    # Bounded repeated edits expose graph/memo growth rather than assuming that
    # immutable snapshots imply cheap retention. Each edit is independently checked.
    for number in range(20):
        edit("repeat-body-edit-%02d" % number, {"m0084": replace(world["m0084"], body=("body-%02d" % number).encode())})
    check(len(index.memo) <= len(world) + 1, "memo occupancy bounded by queried root identities")
    failures = sum(case["mismatches"] for case in cases)
    return {"variant": variant, "pid": os.getpid(), "fixture_identity_sha256": fixture_identity,
            "initial_modules": 1000, "parser": "omitted; explicit immutable declaration/import summaries",
            "cyclic_gc_enabled": gc.isenabled(),
            "contract_pass": failures == 0 and not invariant_failures,
            "mismatch_count": failures, "invariant_failures": invariant_failures,
            "cases": cases, "final_counts": {**index.counts(), **registry.counts()},
            "elapsed_ns": time.perf_counter_ns() - started}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--variant", default="candidate", choices=["candidate", "omit-negative-dependencies",
                        "accept-stale-completion", "publish-cancelled-prefix", "omit-generator-identity"])
    args = parser.parse_args()
    # Retention assertions must not pass merely because an allocation happened
    # to trigger collection of a snapshot-owning reference cycle.
    gc.disable()
    result = run(args.variant)
    print(json.dumps(result, sort_keys=True))
    return 0 if result["contract_pass"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
