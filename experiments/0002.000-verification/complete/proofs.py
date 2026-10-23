#!/usr/bin/env python3
"""Universal solver-trusted proofs for complete source-selected integer branches."""
from __future__ import annotations

import argparse
import gzip
import hashlib
import importlib.metadata
import json
import platform
import resource
import sys
import time
from pathlib import Path

import z3

from semantics import (Buffer, Machine, MAX_I64, MIN_I64, SIZE_MAX, USIZE_MAX, WIDTH,
                       canonical_hash, conjunction, disjunction, load_ir)


def encoder(ir, n, prefix="enc", length=None):
    machine = Machine()
    length = machine.num(0) if length is None else length
    contents = z3.Array(prefix + "_prefix", z3.BitVecSort(WIDTH), z3.BitVecSort(8))
    initial = Buffer("out", contents, length, "u8")
    outcomes = machine.execute(ir["encode"]["body"], {"n": n, "out": initial})
    return {"machine": machine, "outcomes": outcomes, "initial": initial, "n": n}


def decoder(ir, prefix="dec", length=None, cursor=None, output_length=None, contents=None):
    machine = Machine()
    length = z3.BitVec(prefix + "_length", WIDTH) if length is None else length
    cursor = z3.BitVec(prefix + "_cursor", WIDTH) if cursor is None else cursor
    output_length = z3.BitVec(prefix + "_output_length", WIDTH) if output_length is None else output_length
    contents = z3.Array(prefix + "_input", z3.BitVecSort(WIDTH), z3.BitVecSort(8)) if contents is None else contents
    output = z3.Array(prefix + "_values", z3.BitVecSort(WIDTH), machine.value_sort)
    input_ = Buffer("input", contents, length, "u8")
    initial = Buffer("values", output, output_length, "Value")
    outcomes = machine.execute(ir["decode"]["body"], {"input": input_, "values": initial,
                                                       "offset": cursor, "tag": machine.num(2)})
    domain = conjunction([machine.bounded(length, 1, USIZE_MAX),
                          machine.bounded(cursor, 1, SIZE_MAX), cursor <= length,
                          z3.Select(contents, cursor - machine.num(1)) == z3.BitVecVal(2, 8),
                          machine.bounded(output_length, 0, USIZE_MAX)])
    return {"machine": machine, "outcomes": outcomes, "initial": initial, "input": input_,
            "cursor": cursor, "length": length, "output_length": output_length, "domain": domain}


def encoded_bytes(bundle):
    """Read the first nine output positions on actual continuing paths.

    The specification separately checks length/push count. Wrong-size supported
    programs therefore produce failed obligations rather than being excluded.
    """
    machine = bundle["machine"]
    good = [state for state in bundle["outcomes"] if state.status == "Continue"]
    answer = []
    for i in range(9):
        value = machine.num(0)
        for state in reversed(good):
            item = z3.ZeroExt(120, z3.Select(state.env["out"].contents, bundle["initial"].length + machine.num(i)))
            value = z3.If(state.path, item, value)
        answer.append(z3.simplify(value))
    return answer


def lex_lt(left, right):
    return disjunction(conjunction([*[left[j] == right[j] for j in range(i)], left[i] < right[i]])
                       for i in range(len(left)))


def canonical_bytes(n):
    bits = z3.Extract(63, 0, n) ^ z3.BitVecVal(1 << 63, 64)
    return [z3.BitVecVal(2, WIDTH), *[z3.ZeroExt(120, z3.Extract(63 - 8 * i, 56 - 8 * i, bits)) for i in range(8)]]


def payload_value(contents, cursor):
    raw = z3.Concat(*[z3.Select(contents, cursor + z3.BitVecVal(i, WIDTH)) for i in range(8)])
    return raw ^ z3.BitVecVal(1 << 63, 64)


class Checker:
    def __init__(self, seed=17, timeout_ms=10000):
        self.seed, self.timeout_ms = seed, timeout_ms
        self.queries, self.proved = [], {}

    def prove(self, name, assumptions, theorem, dependencies=(), witness=()):
        missing = [dep for dep in dependencies if dep not in self.proved]
        if missing:
            self.queries.append({"name": name, "status": "dependency-unproved", "dependencies": list(dependencies),
                                 "missing": missing, "wall_seconds": 0, "cpu_seconds": 0})
            return False
        solver = z3.Solver()
        solver.set(timeout=self.timeout_ms, random_seed=self.seed)
        solver.add(*assumptions, z3.Not(theorem))
        smt = solver.to_smt2()
        start, cpu = time.perf_counter(), time.process_time()
        status = solver.check()
        result = {"name": name, "status": "proved" if status == z3.unsat else "counterexample" if status == z3.sat else "unknown",
                  "dependencies": list(dependencies), "wall_seconds": time.perf_counter() - start,
                  "cpu_seconds": time.process_time() - cpu, "seed": self.seed, "timeout_ms": self.timeout_ms,
                  "smt2_sha256": hashlib.sha256(smt.encode()).hexdigest(), "smt2_bytes": len(smt.encode()),
                  "statistics": str(solver.statistics()), "_smt2": smt}
        if status == z3.sat:
            model = solver.model()
            result["counterexample"] = str(model)
            result["witness"] = {label: str(model.eval(value, model_completion=True)) for label, value in witness}
        elif status == z3.unknown:
            result["reason"] = solver.reason_unknown()
        else:
            self.proved[name] = z3.Implies(conjunction(assumptions), theorem)
        self.queries.append(result)
        print(json.dumps({"query": name, "status": result["status"], "wall_seconds": result["wall_seconds"]}), file=sys.stderr, flush=True)
        return status == z3.unsat

    def satisfiable(self, name, assumptions, witness=()):
        # Nonvacuity is an existence query, deliberately distinct from a proof.
        solver = z3.Solver()
        solver.set(timeout=self.timeout_ms, random_seed=self.seed)
        solver.add(*assumptions)
        start, cpu = time.perf_counter(), time.process_time()
        status = solver.check()
        smt = solver.to_smt2()
        result = {"name": name, "status": "satisfiable" if status == z3.sat else "inconsistent" if status == z3.unsat else "unknown",
                  "query_kind": "nonvacuity", "dependencies": [], "wall_seconds": time.perf_counter() - start,
                  "cpu_seconds": time.process_time() - cpu, "_smt2": smt,
                  "smt2_sha256": hashlib.sha256(smt.encode()).hexdigest(), "smt2_bytes": len(smt.encode())}
        if status == z3.sat:
            result["witness"] = {label: str(solver.model().eval(value, model_completion=True)) for label, value in witness}
        elif status == z3.unknown:
            result["reason"] = solver.reason_unknown()
        self.queries.append(result)

    def goal(self, goal, statement, names):
        selected = [q for q in self.queries if q["name"] in names]
        statuses = {q["status"] for q in selected}
        status = next((s for s in ("counterexample", "unknown", "dependency-unproved") if s in statuses), "proved")
        if not names or len(selected) != len(names):
            status = "unsupported"
        return {"goal": goal, "status": status, "statement": statement, "queries": names,
                "wall_seconds": sum(q["wall_seconds"] for q in selected)}


def status_path(bundle, status, trap=None):
    return disjunction(state.path for state in bundle["outcomes"]
                       if state.status == status and (trap is None or state.trap == trap))


def all_paths(bundle, predicate):
    return conjunction(z3.Implies(state.path, predicate(state)) for state in bundle["outcomes"])


def no_trap(bundle, code=None):
    return z3.Not(status_path(bundle, "Trap", code))


def prove_complete(ir, checker):
    n64, m64 = z3.BitVecs("integer_n integer_m", 64)
    n, m = z3.SignExt(64, n64), z3.SignExt(64, m64)
    enc = encoder(ir, n)
    other = encoder(ir, m, "other")
    machine = enc["machine"]
    encoded = encoded_bytes(enc)
    canonical = canonical_bytes(n)
    g01 = ["G01.checked-outcome", "G01.exact-bytes"]
    checker.prove(g01[0], [], status_path(enc, "Continue"), witness=[("n", n)])
    exact_empty_output = all_paths(enc, lambda state: conjunction([
        state.env["out"].length == machine.num(9), machine.truth(len(state.pushes) == 9),
        *[z3.ZeroExt(120, z3.Select(state.env["out"].contents, machine.num(i))) == byte for i, byte in enumerate(canonical)]])
        if state.status == "Continue" else machine.truth(True))
    checker.prove(g01[1], [], conjunction([exact_empty_output, *[a == b for a, b in zip(encoded, canonical)]]), witness=[("n", n)])

    dec = decoder(ir)
    dm, cursor, length = dec["machine"], dec["cursor"], dec["length"]
    remaining = length - cursor
    domain = dec["domain"]
    success_domain = conjunction([domain, remaining >= dm.num(8), remaining <= dm.num(SIZE_MAX),
                                  cursor <= dm.num(SIZE_MAX - 8), dec["output_length"] < dm.num(USIZE_MAX)])
    input_ = dec["input"]
    expected = payload_value(input_.contents, cursor)
    witness = [("cursor", cursor), ("length", length), ("output_length", dec["output_length"]),
               *[("byte" + str(i), z3.Select(input_.contents, cursor + dm.num(i))) for i in range(8)]]
    g02 = ["G02.complete-payload-outcome", "G02.checked-intermediates"]
    source_value = all_paths(dec, lambda state: conjunction([
        state.env["values"].length == dec["initial"].length + dm.num(1),
        state.env["offset"] == cursor + dm.num(8),
        z3.Select(state.env["values"].contents, dec["initial"].length) == dm.value_sort.VInt(expected)])
        if state.status == "Continue" else dm.truth(True))
    checker.prove(g02[0], [success_domain], conjunction([status_path(dec, "Continue"), source_value]), witness=witness)
    arithmetic_checks = [z3.Implies(check["path"], check["condition"]) for check in dm.checks
                         if check["code"] == "E_OVERFLOW"]
    checker.prove(g02[1], [success_domain], conjunction(arithmetic_checks), witness=witness)

    # Compose actual complete branches, with the tag and payload written at an
    # arbitrary absolute position, preserving every other input byte.
    rt_cursor = z3.BitVec("roundtrip_cursor", WIDTH)
    rt_array = z3.Array("roundtrip_input_prefix", z3.BitVecSort(WIDTH), z3.BitVecSort(8))
    for i, byte in enumerate(encoded):
        rt_array = z3.Store(rt_array, rt_cursor - machine.num(1) + machine.num(i), z3.Extract(7, 0, byte))
    rt = decoder(ir, "roundtrip", length=rt_cursor + machine.num(8), cursor=rt_cursor,
                 output_length=machine.num(0), contents=rt_array)
    rt_domain = machine.bounded(rt_cursor, 1, SIZE_MAX - 8)
    rt_correct = all_paths(rt, lambda state: conjunction([
        state.env["offset"] == rt_cursor + machine.num(8),
        state.env["values"].length == machine.num(1),
        z3.Select(state.env["values"].contents, machine.num(0)) == rt["machine"].value_sort.VInt(n64)])
        if state.status == "Continue" else machine.truth(True))
    g03 = ["G03.roundtrip-complete"]
    checker.prove(g03[0], [rt_domain], conjunction([status_path(rt, "Continue"), rt_correct]), g01 + g02,
                  witness=[("n", n), ("cursor", rt_cursor)])
    g04 = ["G04.order-iff"]
    checker.prove(g04[0], [], (n64 < m64) == lex_lt(encoded, encoded_bytes(other)), g01,
                  witness=[("n", n), ("m", m)])

    g05 = ["G05.no-bounds-trap", "G05.outcome-cover", "G05.exact-normal", "G05.large-length-overflow", "G05.high-cursor-overflow", "G05.input-frame"]
    checker.prove(g05[0], [domain], no_trap(dec, "E_INDEX_OUT_OF_RANGE"), witness=witness)
    checker.prove(g05[1], [domain], disjunction(state.path for state in dec["outcomes"]), witness=witness)
    normal = all_paths(dec, lambda state: conjunction([
        state.env["offset"] == cursor + dm.num(8),
        state.env["values"].length == dec["initial"].length + dm.num(1),
        z3.Select(state.env["values"].contents, dec["initial"].length) == dm.value_sort.VInt(expected),
        dm.truth(len(state.reads) == 8 and len(state.pushes) == 1)]) if state.status == "Continue" else dm.truth(True))
    checker.prove(g05[2], [success_domain], conjunction([status_path(dec, "Continue"), normal]), witness=witness)
    checker.prove(g05[3], [domain, remaining > dm.num(SIZE_MAX)],
                  conjunction([status_path(dec, "Trap", "E_OVERFLOW"), all_paths(dec, lambda state: conjunction([
                      state.env["offset"] == cursor, state.env["values"].contents == dec["initial"].contents,
                      dm.truth(len(state.reads) == 0 and len(state.pushes) == 0)]))]), witness=witness)
    checker.prove(g05[4], [domain, remaining >= dm.num(8), remaining <= dm.num(SIZE_MAX), cursor > dm.num(SIZE_MAX - 8)],
                  conjunction([status_path(dec, "Trap", "E_OVERFLOW"), all_paths(dec, lambda state: conjunction([
                      state.env["offset"] == dm.num(SIZE_MAX), state.env["values"].contents == dec["initial"].contents,
                      dm.truth(len(state.pushes) == 0), dm.num(len(state.reads)) == dm.num(SIZE_MAX) - cursor + dm.num(1)]))]), witness=witness)
    checker.prove(g05[5], [domain], all_paths(dec, lambda state: conjunction([
        state.env["input"].contents == input_.contents, state.env["input"].length == length])), witness=witness)

    # Universal framing uses a free arbitrary index rather than quantifying over
    # a finite list or imposing a sampled maximum input/prefix length.
    initial_len, index = z3.BitVecs("encoder_output_length arbitrary_prefix_index", WIDTH)
    framed = encoder(ir, n, "framed", initial_len)
    frame_domain = machine.bounded(initial_len, 0, USIZE_MAX)
    frame_index = conjunction([index >= machine.num(0), index < initial_len])
    g06 = ["G06.old-prefix-all-outcomes", "G06.append-exact-normal", "G06.capacity-outcome", "G06.decode-prefix-all-outcomes"]
    checker.prove(g06[0], [frame_domain, frame_index], all_paths(framed, lambda state:
                  z3.Select(state.env["out"].contents, index) == z3.Select(framed["initial"].contents, index)), witness=[("length", initial_len), ("index", index)])
    exact_append = all_paths(framed, lambda state: conjunction([
        state.env["out"].length == initial_len + machine.num(9), machine.truth(len(state.pushes) == 9),
        *[z3.Select(state.env["out"].contents, initial_len + machine.num(i)) == z3.Extract(7, 0, byte) for i, byte in enumerate(canonical)]])
        if state.status == "Continue" else machine.truth(True))
    checker.prove(g06[1], [frame_domain, initial_len <= machine.num(USIZE_MAX - 9)],
                  conjunction([status_path(framed, "Continue"), exact_append]), g01, witness=[("n", n), ("length", initial_len)])
    checker.prove(g06[2], [frame_domain, initial_len > machine.num(USIZE_MAX - 9)],
                  conjunction([status_path(framed, "HostAbort"), no_trap(framed),
                  all_paths(framed, lambda state: conjunction([state.env["out"].length == machine.num(USIZE_MAX),
                      machine.num(len(state.pushes)) == machine.num(USIZE_MAX) - initial_len]))]),
                  witness=[("length", initial_len)])
    checker.prove(g06[3], [domain, index >= dm.num(0), index < dec["initial"].length],
                  all_paths(dec, lambda state: z3.Select(state.env["values"].contents, index) == z3.Select(dec["initial"].contents, index)), witness=witness)

    g07 = ["G07.truncated-none-no-read"]
    truncated = conjunction([domain, remaining >= dm.num(0), remaining < dm.num(8)])
    checker.prove(g07[0], [truncated], conjunction([status_path(dec, "None"), no_trap(dec),
        all_paths(dec, lambda state: conjunction([state.env["offset"] == cursor,
            state.env["values"].contents == dec["initial"].contents, state.env["values"].length == dec["initial"].length,
            dm.truth(len(state.reads) == 0 and len(state.pushes) == 0)]))]), witness=witness)

    checker.satisfiable("nonvacuity.decode-entry", [domain], witness)
    checker.satisfiable("nonvacuity.normal", [success_domain], witness)
    checker.satisfiable("nonvacuity.truncated", [truncated], witness)
    checker.satisfiable("nonvacuity.large-length-overflow", [domain, remaining > dm.num(SIZE_MAX)], witness)
    checker.satisfiable("nonvacuity.high-cursor-overflow", [domain, remaining >= dm.num(8), remaining <= dm.num(SIZE_MAX), cursor > dm.num(SIZE_MAX - 8)], witness)
    checker.satisfiable("nonvacuity.roundtrip", [rt_domain], [("cursor", rt_cursor)])
    checker.satisfiable("nonvacuity.output-prefix", [frame_domain, frame_index], [("length", initial_len), ("index", index)])
    checker.satisfiable("nonvacuity.abstract-capacity", [frame_domain, initial_len > machine.num(USIZE_MAX - 9)], [("length", initial_len)])

    statements = [
        ("G01", "All i64 values: complete selected encoder continues with exact tag2 and eight specified bytes on a successful host.", g01),
        ("G02", "All eight-byte payloads: each actual decoder intermediate remains in range on the normal cursor/length domain.", g02),
        ("G03", "All i64 values and absolute representable successful cursors: complete selected branch composition recovers the value, advances eight and appends once.", g03),
        ("G04", "All i64 pairs: strict integer order iff exact complete nine-byte branch output compares lexicographically.", g04),
        ("G05", "All host usize64 input lengths and reachable typed cursors: no bounds trap; exact normal, large-length and high-cursor overflow outcomes.", g05),
        ("G06", "Arbitrary input/output prefixes: every modeled completed outcome preserves old prefix; normal encoder appends exact bytes, capacity failure is fatal host abort.", g06),
        ("G07", "All tag2 entries with zero through seven remaining bytes: None, unchanged absolute cursor/output, zero payload reads/pushes and no Laser trap.", g07)]
    return [checker.goal(*entry) for entry in statements], {"encoder": enc, "decoder": dec, "framed_encoder": framed}


def require_solver_version():
    version = importlib.metadata.version("z3-solver")
    if version != "4.15.3.0" or z3.get_version_string() != "4.15.3":
        raise RuntimeError("requires z3-solver 4.15.3.0 / library 4.15.3")
    return version


def loop_bounds(statements):
    result = []
    for statement in statements:
        if statement["kind"] == "for":
            result.append({key: statement[key] for key in ("type", "start", "end", "inclusive", "span")})
            result.extend(loop_bounds(statement["body"]))
        elif statement["kind"] == "if":
            result.extend(loop_bounds(statement["then"]))
            result.extend(loop_bounds(statement["else"]))
    return result


def run(ir, seed=17, timeout_ms=10000):
    version = require_solver_version()
    start, cpu = time.perf_counter(), time.process_time()
    checker = Checker(seed, timeout_ms)
    report = {"schema": "laser-codec-complete-proof-report-v1", "source": ir["source"], "ir_sha256": ir["ir_sha256"],
              "solver": {"name": "Z3", "library": z3.get_version_string(), "package": version},
              "python": platform.python_version(), "seed": seed, "timeout_ms": timeout_ms,
              "trust": "solver-trusted unsat; no independently checked certificate; parser/typechecker/bridge, Python semantics and host correspondence are trusted",
              "assumptions": ["64-bit host usize; actual Pilot i128 numeric storage and checked target-kind arithmetic",
                  "decode entry immediately after successful tag2 read/advance: 1<=cursor<=size_max and cursor<=length<=usize_max",
                  "immutable input view; uniquely reserved mutable output place; no mutation/alias invalidation during selected branch",
                  "host resources may fatally abort at any evaluator transition; no assertion about observable postabort state",
                  "Continue/None/Laser Trap observations are conditional on host execution reaching that outcome; host failures are not catchable Laser allocation errors"],
              "scope": "selected Value.Int/tag2 branches, including state/outcomes; no theorem for outer variable-length traversal or other enum/tag branches",
              "bound_dependencies": {"source_loop_bounds": {branch: loop_bounds(ir[branch]["body"]) for branch in ("encode", "decode")},
                                     "host_usize_bits": 64, "numeric_storage_bits": WIDTH, "size_max": str(SIZE_MAX),
                                     "arithmetic_check_width": 256, "expansion_resource_limit": 256,
                                     "bound_policy": "all actual fixed source iterations; all i64 values/payload bytes and all modeled host lengths; no sampled buffer-length cutoff"},
              "primitive_contracts": {"len": "returns usize length as unchecked positive i128 even above size_max", "index": "absolute usize index; failed access traps before read",
                  "list_push_success": "append exactly one item; preserve old prefix and all disjoint state", "allocation_failure": "fatal host failure; safe overapproximation allows abort at any evaluator transition; no postabort observable postcondition",
                  "capacity_failure": "attempted push at usize_max is fatal host capacity failure", "numeric": "each actual typed intermediate checked, left-before-right and short-circuit preserved; signed i128 bit operations"}}
    try:
        goals, bundles = prove_complete(ir, checker)
        report["goals"] = goals
        report["nonvacuity"] = {"status": "satisfiable" if all(q["status"] == "satisfiable" for q in checker.queries if q.get("query_kind") == "nonvacuity") else "unestablished",
                                 "queries": [q["name"] for q in checker.queries if q.get("query_kind") == "nonvacuity"]}
        report["outcomes"] = {label: [{"status": state.status, "trap": state.trap,
                                       "cursor": state.env["offset"].sexpr() if "offset" in state.env else None,
                                       "pushes": len(state.pushes), "reads": len(state.reads), "span": state.span}
                                      for state in bundle["outcomes"]] for label, bundle in bundles.items()}
        # C-level SMT serialization retains exact expressions and avoids the
        # Python pretty-printer's expensive, truncated rendering of large DAGs.
        report["_semantics"] = {label: {
            "outcomes": [{"status": state.status, "trap": state.trap, "span": state.span,
                          "path_smt": state.path.sexpr(),
                          "environment_smt": {key: {"contents": value.contents.sexpr(), "length": value.length.sexpr(), "kind": value.kind}
                                              if isinstance(value, Buffer) else value.sexpr() for key, value in state.env.items()},
                          "reads": [{key: value.sexpr() if isinstance(value, z3.AstRef) else value for key, value in item.items()} for item in state.reads],
                          "pushes": [{key: value.sexpr() if isinstance(value, z3.AstRef) else value for key, value in item.items()} for item in state.pushes]}
                         for state in bundle["outcomes"]],
            "generated_vcs": [{"kind": item["kind"], "code": item["code"], "span": item["span"],
                               "path_smt": item["path"].sexpr(), "condition_smt": item["condition"].sexpr()}
                              for item in bundle["machine"].checks],
            "fatal_host_resource_outcomes": [{"status": "HostAbort", "transition": item["transition"],
                                               "span": item["state"].span, "path_smt": item["state"].path.sexpr(),
                                               "completed_pushes": len(item["state"].pushes),
                                               "observation": "fatal termination; no postabort observable state contract"}
                                              for item in bundle["machine"].resource_outcomes]} for label, bundle in bundles.items()}
        report["generated_checks"] = {label: [{"kind": item["kind"], "code": item["code"], "span": item["span"]}
                                              for item in bundle["machine"].checks] for label, bundle in bundles.items()}
        report["allocation_model"] = {"policy": "host may abort at any interpreter transition; explicit primitive sites are illustrative, not a complete allocator census",
                                      "primitive_sites": {label: len(bundle["machine"].allocations) for label, bundle in bundles.items()},
                                      "overapproximated_fatal_outcomes": {label: len(bundle["machine"].resource_outcomes) for label, bundle in bundles.items()}}
    except (ValueError, KeyError, TypeError, z3.Z3Exception) as error:
        report.update(status="unsupported", error=str(error), goals=[{"goal": "G0" + str(i), "status": "unsupported"} for i in range(1, 8)])
    report.update(queries=checker.queries, wall_seconds=time.perf_counter() - start, cpu_seconds=time.process_time() - cpu,
                  peak_rss_bytes=resource.getrusage(resource.RUSAGE_SELF).ru_maxrss * (1 if sys.platform == "darwin" else 1024))
    for query in report["queries"]:
        query["bound_dependencies"] = "report.bound_dependencies; exact domain and source term in saved SMT2"
    return report


def main():
    process_start, process_cpu = time.perf_counter(), time.process_time()
    parser = argparse.ArgumentParser()
    parser.add_argument("--ir", required=True)
    parser.add_argument("--output", required=True)
    parser.add_argument("--seed", type=int, default=17)
    parser.add_argument("--timeout-ms", type=int, default=10000)
    args = parser.parse_args()
    if not 1 <= args.timeout_ms <= 30000:
        parser.error("timeout must be 1..30000ms")
    try:
        report = run(load_ir(args.ir), args.seed, args.timeout_ms)
    except (ValueError, KeyError, OSError, RuntimeError) as error:
        report = {"schema": "laser-codec-complete-proof-report-v1", "status": "binding-or-setup-rejected", "error": str(error), "goals": [], "queries": []}
    queries = {q["name"]: q.pop("_smt2") for q in report["queries"] if "_smt2" in q}
    artifact = Path(args.output).with_suffix(".queries.json.gz")
    artifact.write_bytes(gzip.compress(json.dumps(queries, sort_keys=True).encode(), mtime=0))
    report["query_artifact"] = {"path": str(artifact), "bytes": artifact.stat().st_size,
                                "sha256": hashlib.sha256(artifact.read_bytes()).hexdigest()}
    semantics_artifact = Path(args.output).with_suffix(".semantics.json.gz")
    semantics_artifact.write_bytes(gzip.compress(json.dumps(report.pop("_semantics", {}), sort_keys=True).encode(), mtime=0))
    report["semantics_artifact"] = {"path": str(semantics_artifact), "bytes": semantics_artifact.stat().st_size,
                                    "sha256": hashlib.sha256(semantics_artifact.read_bytes()).hexdigest()}
    report["certificate"] = {"status": "not-emitted", "reason": "SMT2 inputs are reproducibility artifacts, not independently checked proofs"}
    report["process_wall_seconds_before_report_write"] = time.perf_counter() - process_start
    report["process_cpu_seconds_before_report_write"] = time.process_time() - process_cpu
    Path(args.output).write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({"output": args.output, "status": report.get("status", "checked"), "goals": {g["goal"]: g["status"] for g in report["goals"]}}))
    return 0 if report.get("status") is None else 2


if __name__ == "__main__":
    raise SystemExit(main())
