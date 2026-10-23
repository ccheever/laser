#!/usr/bin/env python3
"""Two solver-trusted routes over one extracted codec IR. No Lean certificate.

The arithmetic arm uses Int and explicitly checked fixed-base identities. The
bitvector arm completely unrolls the source's fixed loops into BV64 expressions,
and proves widened overflow guards separately from functional identities.
"""
from __future__ import annotations

import argparse
import hashlib
import gzip
import importlib.metadata
import json
import platform
import resource
import sys
import time
from pathlib import Path

import z3

from codec_terms import BASE, MAX_I64, MIN_I64, SIGN, integer_bounds, decode_terms, encode_terms, ir_hash, load_ir


class Symbolic:
    def __init__(self, arm):
        self.arm = arm
        self.guards = []

    def number(self, value):
        return z3.IntVal(value) if self.arm == "arithmetic" else z3.BitVecVal(value, 64)

    def variable(self, name):
        return z3.Int(name) if self.arm == "arithmetic" else z3.BitVec(name, 64)

    def signed(self, value):
        return value if self.arm == "arithmetic" else z3.BV2Int(value, is_signed=True)

    def bounded(self, value, low=MIN_I64, high=MAX_I64):
        if self.arm == "arithmetic":
            return z3.And(value >= low, value <= high)
        # Bounds are checked as bitvectors, so this route remains QF_BV.
        return z3.And(value >= self.number(low), value <= self.number(high))

    def byte(self, value):
        return self.bounded(value, 0, 255)

    def record(self, op, check):
        self.guards.append((op, z3.simplify(check)))

    def constant(self, value):
        reduced = z3.simplify(value)
        if z3.is_int_value(reduced):
            return reduced.as_long()
        if z3.is_bv_value(reduced):
            return reduced.as_signed_long()
        raise ValueError("restricted arithmetic lowering needs a concrete shift/mask operand")

    def binary(self, op, left, right, kind):
        if op in ("+", "-", "*"):
            low, high = integer_bounds(kind)
            if self.arm == "arithmetic":
                result = {"+": lambda: left + right, "-": lambda: left - right,
                          "*": lambda: left * right}[op]()
                self.record(op + ":" + kind, self.bounded(result, low, high))
            else:
                wide_left, wide_right = z3.SignExt(64, left), z3.SignExt(64, right)
                wide = {"+": lambda: wide_left + wide_right,
                        "-": lambda: wide_left - wide_right,
                        "*": lambda: wide_left * wide_right}[op]()
                self.record(op + ":" + kind, z3.And(wide >= z3.BitVecVal(low, 128),
                                       wide <= z3.BitVecVal(high, 128)))
                result = {"+": lambda: left + right, "-": lambda: left - right,
                          "*": lambda: left * right}[op]()
            return result
        if op == ">>":
            self.record("shift-count:" + kind, self.bounded(right, 0, {"i64": 64, "i53": 54, "size": 53, "u8": 8}[kind] - 1))
            if self.arm == "arithmetic":
                result = left / (1 << self.constant(right))
            else:
                result = left >> right
            self.record("shift-result:" + kind, self.bounded(result, *integer_bounds(kind)))
            return result
        if op == "&":
            if self.arm == "arithmetic":
                if self.constant(right) != 255:
                    raise ValueError("Int bitmask lowering only supports exact mask255")
                result = left % 256
            else:
                result = left & right
            self.record("mask-result:" + kind, self.bounded(result, *integer_bounds(kind)))
            return result
        if op == "^":
            if self.arm == "arithmetic":
                if self.constant(right) != 128:
                    raise ValueError("Int xor lowering only supports byte xor128")
                self.record("xor-byte-domain", self.byte(left))
                result = z3.If(left < 128, left + 128, left - 128)
            else:
                result = left ^ right
            self.record("xor-result:" + kind, self.bounded(result, *integer_bounds(kind)))
            return result
        if op == "==":
            return left == right
        if op == ">=":
            return left >= right
        if op == "<":
            return left < right
        raise ValueError(f"unsupported source operator: {op}")

    def cast(self, target, value):
        if target == "i64":
            self.record("cast-i64", self.bounded(value))
        elif target == "u8":
            self.record("cast-u8", self.byte(value))
        else:
            raise ValueError(f"unsupported source cast: {target}")
        return value

    def branch(self, condition, then, otherwise):
        start = len(self.guards)
        yes = then()
        positive = self.guards[start:]
        del self.guards[start:]
        no = otherwise()
        negative = self.guards[start:]
        del self.guards[start:]
        self.guards.extend((op, z3.Implies(condition, guard)) for op, guard in positive)
        self.guards.extend((op, z3.Implies(z3.Not(condition), guard)) for op, guard in negative)
        return z3.If(condition, yes, no)


def conjunction(items):
    return z3.And(*items)


def lex_lt(left, right):
    return z3.Or(*[z3.And(*[left[j] == right[j] for j in range(i)], left[i] < right[i])
                   for i in range(len(left))])


def weight(bytes_):
    return sum(byte * 256 ** (7 - i) for i, byte in enumerate(bytes_))


class Checker:
    def __init__(self, arm, seed, timeout_ms):
        self.arm, self.seed, self.timeout_ms = arm, seed, timeout_ms
        self.queries = []
        self.proved = {}

    def prove(self, name, assumptions, theorem, dependencies=()):
        missing = [dep for dep in dependencies if dep not in self.proved]
        if missing:
            result = {"name": name, "status": "dependency-unproved", "dependencies": list(dependencies),
                      "missing": missing, "wall_seconds": 0, "cpu_seconds": 0}
            self.queries.append(result)
            return False
        solver = z3.Solver()
        solver.set(timeout=self.timeout_ms, random_seed=self.seed)
        solver.add(*assumptions, z3.Not(theorem))
        smt = solver.to_smt2()
        start, cpu = time.perf_counter(), time.process_time()
        status = solver.check()
        result = {"name": name, "status": ("proved" if status == z3.unsat else "counterexample" if status == z3.sat else "unknown"),
                  "wall_seconds": time.perf_counter() - start,
                  "cpu_seconds": time.process_time() - cpu,
                  "seed": self.seed, "timeout_ms": self.timeout_ms,
                  "dependencies": list(dependencies),
                  "smt2_sha256": hashlib.sha256(smt.encode()).hexdigest(),
                  "assertion_count": len(solver.assertions()), "smt2_bytes": len(smt.encode()), "_smt2": smt,
                  "statistics": str(solver.statistics())}
        if status == z3.sat:
            result["counterexample"] = str(solver.model())
        elif status == z3.unknown:
            result["reason"] = solver.reason_unknown()
        else:
            self.proved[name] = z3.Implies(conjunction(assumptions), theorem)
        self.queries.append(result)
        return status == z3.unsat

    def grouped(self, goal, names, statement):
        selected = [query for query in self.queries if query["name"] in names]
        statuses = [query["status"] for query in selected]
        if len(selected) != len(names):
            status = "unsupported"
        elif "counterexample" in statuses:
            status = "counterexample"
        elif "unknown" in statuses:
            status = "unknown"
        elif "dependency-unproved" in statuses:
            status = "dependency-unproved"
        else:
            status = "proved"
        return {"goal": goal, "status": status, "statement": statement, "queries": names,
                "wall_seconds": sum(query["wall_seconds"] for query in selected)}


def prove_arithmetic(ir, checker):
    engine = Symbolic("arithmetic")
    n, m = z3.Ints("n m")
    domain_n, domain_m = engine.bounded(n), engine.bounded(m)
    encoded = encode_terms(ir, n, engine)
    enc_guards = list(engine.guards)
    g01 = []
    for i, byte in enumerate(encoded):
        name = f"G01.byte{i}"
        g01.append(name)
        canonical = ((n + SIGN) / (256 ** (7 - i))) % 256
        checker.prove(name, [domain_n], z3.And(byte == canonical, engine.byte(byte)))
    g01.append("G01.checked-operations")
    checker.prove(g01[-1], [domain_n], conjunction(guard for _, guard in enc_guards))

    payload = list(z3.Ints("b0 b1 b2 b3 b4 b5 b6 b7"))
    engine.guards = []
    decoded, prefixes = decode_terms(ir, payload, engine)
    payload_domain = conjunction(engine.byte(byte) for byte in payload)
    g02 = []
    # Prefix equations are source derived. Each finite prefix theorem is the
    # exact signed-prefix invariant, and contains its actual multiplication.
    for k, prefix in enumerate(prefixes, start=1):
        name = f"G02.prefix{k}"
        g02.append(name)
        limit = 1 << (8 * k - 1)
        checker.prove(name, [payload_domain], z3.And(prefix >= -limit, prefix < limit))
    g02.append("G02.checked-operations")
    checker.prove(g02[-1], [payload_domain], conjunction(guard for _, guard in engine.guards))

    # Explicit base decomposition facts, each proved before being used. They
    # are arithmetic identities, rather than axioms about the source body.
    x = z3.Int("lemma_x")
    decomposition = []
    for i in range(8):
        p = 256 ** i
        formula = x / p == (x / (p * 256)) * 256 + (x / p) % 256
        name = f"lemma.base-decomposition{i}"
        checker.prove(name, [], formula)
        decomposition.append(name)
    reconstruct = weight([((x / (256 ** (7 - i))) % 256) for i in range(8)]) == x
    reconstruction_premises = [x >= 0, x < 1 << 64]
    for name in decomposition:
        if name in checker.proved:
            reconstruction_premises.append(checker.proved[name])
    checker.prove("lemma.eight-digit-reconstruction", reconstruction_premises, reconstruct,
                  decomposition)

    # This equation checks the complete source decoder for arbitrary bytes.
    # The 2^63 bias is exactly supplied by the source high-byte xor/sign branch.
    decoder_equation = decoded + SIGN == weight(payload)
    checker.prove("lemma.source-decoder-value", [payload_domain], decoder_equation)
    engine.guards = []
    roundtrip, _ = decode_terms(ir, encoded, engine)
    rt_guards = list(engine.guards)
    canonical_facts = [checker.proved[name] for name in g01 if name in checker.proved]
    reconstruction_at_n = []
    if "lemma.eight-digit-reconstruction" in checker.proved:
        reconstruction_at_n = [z3.substitute(checker.proved["lemma.eight-digit-reconstruction"], (x, n + SIGN))]
    decoder_at_encoded = []
    if "lemma.source-decoder-value" in checker.proved:
        decoder_at_encoded = [z3.substitute(checker.proved["lemma.source-decoder-value"],
                                           *zip(payload, encoded))]
    g03 = ["G03.roundtrip", "G03.checked-composition"]
    checker.prove(g03[0], [domain_n, *canonical_facts, *reconstruction_at_n, *decoder_at_encoded],
                  roundtrip == n, [*g01, *g02, "lemma.eight-digit-reconstruction",
                                   "lemma.source-decoder-value"])
    checker.prove(g03[1], [domain_n, *canonical_facts],
                  conjunction(guard for _, guard in [*enc_guards, *rt_guards]), [*g01, *g02])

    other = encode_terms(ir, m, Symbolic("arithmetic"))
    a, b = list(z3.Ints("a0 a1 a2 a3 a4 a5 a6 a7")), list(z3.Ints("c0 c1 c2 c3 c4 c5 c6 c7"))
    digits_domain = conjunction(engine.byte(v) for v in [*a, *b])
    order_law = (weight(a) < weight(b)) == lex_lt(a, b)
    checker.prove("lemma.positional-order", [digits_domain], order_law)
    encoder_value = weight(encoded) == n + SIGN
    checker.prove("lemma.source-encoder-value", [domain_n, *canonical_facts, *reconstruction_at_n],
                  encoder_value, [*g01, "lemma.eight-digit-reconstruction"])
    order_premises = [domain_n, domain_m]
    if "lemma.source-encoder-value" in checker.proved:
        order_premises.extend([checker.proved["lemma.source-encoder-value"],
                               z3.substitute(checker.proved["lemma.source-encoder-value"], (n, m))])
    if "lemma.positional-order" in checker.proved:
        order_premises.append(z3.substitute(checker.proved["lemma.positional-order"],
                                           *zip([*a, *b], [*encoded, *other])))
    g04 = ["G04.order-iff"]
    checker.prove(g04[0], order_premises,
                  z3.And(z3.BoolVal(ir["encode"]["tag"] == 2), (n < m) == lex_lt(encoded, other)),
                  [*g01, "lemma.source-encoder-value", "lemma.positional-order"])
    reuse(checker, n, m, domain_n, domain_m, encoded, other)
    return goal_reports(checker, g01, g02, g03, g04), enc_guards


def prove_bitvector(ir, checker):
    engine = Symbolic("bitvector")
    n, m = z3.BitVecs("n m", 64)
    encoded = encode_terms(ir, n, engine)
    enc_guards = list(engine.guards)
    g01 = []
    for i, byte in enumerate(encoded):
        name = f"G01.byte{i}"
        g01.append(name)
        expected = z3.ZeroExt(56, z3.Extract(63 - i * 8, 56 - i * 8, n ^ engine.number(SIGN)))
        checker.prove(name, [], z3.And(byte == expected, engine.byte(byte)))
    g01.append("G01.checked-operations")
    checker.prove(g01[-1], [], conjunction(guard for _, guard in enc_guards))

    payload = list(z3.BitVecs("b0 b1 b2 b3 b4 b5 b6 b7", 64))
    payload_domain = conjunction(engine.byte(byte) for byte in payload)
    engine.guards = []
    decoded, prefixes = decode_terms(ir, payload, engine)
    g02 = []
    for k, prefix in enumerate(prefixes, start=1):
        name = f"G02.prefix{k}"
        g02.append(name)
        limit = 1 << (8 * k - 1)
        checker.prove(name, [payload_domain], engine.bounded(prefix, -limit, limit - 1))
    # Every source +,-,* separately records a signed128 bound BEFORE narrowing.
    g02.append("G02.checked-operations")
    checker.prove(g02[-1], [payload_domain], conjunction(guard for _, guard in engine.guards))
    engine.guards = []
    roundtrip, _ = decode_terms(ir, encoded, engine)
    g03 = ["G03.roundtrip", "G03.checked-composition"]
    checker.prove(g03[0], [], roundtrip == n, [*g01, *g02])
    checker.prove(g03[1], [], conjunction(guard for _, guard in [*enc_guards, *engine.guards]),
                  [*g01, *g02])
    other = encode_terms(ir, m, Symbolic("bitvector"))
    g04 = ["G04.order-iff"]
    checker.prove(g04[0], [],
                  z3.And(z3.BoolVal(ir["encode"]["tag"] == 2), (n < m) == lex_lt(encoded, other)), g01)
    reuse(checker, n, m, z3.BoolVal(True), z3.BoolVal(True), encoded, other)
    return goal_reports(checker, g01, g02, g03, g04), enc_guards


def reuse(checker, n, m, domain_n, domain_m, encoded, other):
    # A call-level Boolean abstracts the comparator result. Successful G04 is
    # required to instantiate this law for the current source/IR; implementation
    # terms are not replayed in the held-out helper's proof query.
    key_m_lt_n = z3.Bool("call_level_key_m_lt_n")
    comparator_contract = key_m_lt_n == (m < n)
    selected = z3.If(z3.Not(key_m_lt_n), n, m)
    checker.prove("reuse.synthetic-min", [domain_n, domain_m, comparator_contract],
                  selected == z3.If(n <= m, n, m), ["G04.order-iff"])


def goal_reports(checker, g01, g02, g03, g04):
    return [checker.grouped("G01", g01, "For all i64 n and positions0..7, checked source shift/mask/sign byte equals the big-endian digit of n+2^63."),
            checker.grouped("G02", g02, "For all eight-byte payloads, all source decoder prefix operations including multiply before add stay in i64."),
            checker.grouped("G03", g03, "For all i64 n, complete source integer encode/decode returns n with no checked integer failure."),
            checker.grouped("G04", g04, "For all i64 n,m, n<m iff the exact tag2 plus eight source bytes compare lexicographically less.")]


def require_solver_version():
    version = importlib.metadata.version("z3-solver")
    if version != "4.15.3.0":
        raise RuntimeError(f"Expected z3-solver 4.15.3.0, got {version}")
    if z3.get_version_string() != "4.15.3":
        raise RuntimeError(f"Expected Z3 library 4.15.3, got {z3.get_version_string()}")
    return version


def run(ir, arms, seed, timeout_ms):
    version = require_solver_version()
    started, cpu = time.perf_counter(), time.process_time()
    report = {"schema": "laser-codec-proof-report-v1", "source": ir["source"],
              "ir_sha256": ir_hash(ir), "solver": {"name": "Z3", "version": z3.get_version_string(), "package_version": version},
              "python": platform.python_version(), "seed": seed, "timeout_ms": timeout_ms,
              "trust": "solver-trusted unsat; no Lean/kernel/certificate checking; source bridge and primitive correspondence are trusted",
              "arithmetic_primitive_lowering": {"shift": "signed arithmetic x>>k=floor(x/2^k), checked constant k in0..63",
                  "mask": "two's-complement x&255=x mod256 for i64 x",
                  "xor": "only x xor128 with separately proved 0<=x<=255, then x+128 if x<128 else x-128",
                  "status": "restricted primitive interpretation, trusted semantic correspondence; arithmetic identities and domain guards proved below"},
              "assumptions": ["input integer is i64; input payload consists of exactly eight u8 values",
                  "tag2 and source fixed loop bounds; source/IR hash binding checked before solving",
                  "integer primitive semantics from selected Pilot snapshot; no allocation, list frame, cursor safety, malformed-length or host theorem"],
              "arms": []}
    for arm in arms:
        arm_start, arm_cpu = time.perf_counter(), time.process_time()
        checker = Checker(arm, seed, timeout_ms)
        try:
            goals, guards = (prove_arithmetic if arm == "arithmetic" else prove_bitvector)(ir, checker)
            outcome = {"arm": arm, "goals": goals, "queries": checker.queries,
                       "encoder_checked_operations": [op for op, _ in guards],
                       "reuse": {"classification": "hand-modeled synthetic mechanics test; no production reuse or break-even evidence",
                                 "call_level_contract": "key(m)<key(n) iff m<n; instantiated only after current-source G04 succeeds; implementation terms not replayed",
                                 "status": next(q["status"] for q in checker.queries if q["name"] == "reuse.synthetic-min")}}
        except (ValueError, KeyError, TypeError, z3.Z3Exception) as error:
            outcome = {"arm": arm, "status": "unsupported", "error": str(error), "queries": checker.queries,
                       "goals": [{"goal": goal, "status": "unsupported"} for goal in ("G01", "G02", "G03", "G04")]}
        outcome.update(wall_seconds=time.perf_counter() - arm_start, cpu_seconds=time.process_time() - arm_cpu)
        report["arms"].append(outcome)
    report.update(wall_seconds=time.perf_counter() - started, cpu_seconds=time.process_time() - cpu,
                  peak_rss_bytes=resource.getrusage(resource.RUSAGE_SELF).ru_maxrss * (1 if sys.platform == "darwin" else 1024))
    return report


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--ir", required=True)
    parser.add_argument("--output", required=True)
    parser.add_argument("--arms", default="arithmetic,bitvector")
    parser.add_argument("--seed", type=int, default=17)
    parser.add_argument("--timeout-ms", type=int, default=5000)
    args = parser.parse_args()
    arms = args.arms.split(",")
    if not arms or any(arm not in ("arithmetic", "bitvector") for arm in arms):
        parser.error("arms must be arithmetic and/or bitvector")
    if not 1 <= args.timeout_ms <= 30000:
        parser.error("query timeout must be in1..30000ms")
    started = time.perf_counter()
    try:
        report = run(load_ir(args.ir), arms, args.seed, args.timeout_ms)
    except RuntimeError as error:
        report = {"schema": "laser-codec-proof-report-v1", "status": "setup-rejected", "error": str(error),
                  "wall_seconds": time.perf_counter() - started, "arms": []}
    except (OSError, ValueError, KeyError) as error:
        report = {"schema": "laser-codec-proof-report-v1", "status": "binding-rejected", "error": str(error),
                  "wall_seconds": time.perf_counter() - started, "arms": []}
    artifact = Path(args.output).with_suffix(".queries.json.gz")
    queries = {}
    for arm in report["arms"]:
        for query in arm.get("queries", []):
            if "_smt2" in query:
                queries[arm["arm"] + "/" + query["name"]] = query.pop("_smt2")
    if queries:
        artifact.write_bytes(gzip.compress(json.dumps(queries, sort_keys=True).encode(), mtime=0))
        report["query_artifact"] = {"path": str(artifact), "bytes": artifact.stat().st_size,
                                    "sha256": hashlib.sha256(artifact.read_bytes()).hexdigest()}
    report["certificate"] = {"status": "not-emitted", "reason": "solver-trusted results; SMT2 inputs are reproducibility artifacts, not proof certificates"}
    Path(args.output).write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({"output": args.output, "status": report.get("status", "checked"),
                      "wall_seconds": report["wall_seconds"],
                      "goals": {arm["arm"]: {g["goal"]: g["status"] for g in arm["goals"]}
                                for arm in report["arms"]}}))


if __name__ == "__main__":
    main()
