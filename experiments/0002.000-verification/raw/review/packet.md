Review this authorized experiment for substantive correctness problems, especially unsound positive results, unchecked source/model mismatch, checked arithmetic type fidelity, dropped failure guards, inappropriate induction/cost claims, and a misleading experimental comparison. You are ONE reviewer. No spawning, no clones, no remote commands. Read-only local /Users/ccheever/projects/laser only if you need more context. Do not modify files. Do not review unrelated dirty worktree. Do not invent defects; identify exact line/condition and distinguishing example. Output verdict READY or CHANGES, findings ranked by materiality, and remaining evidence limits. You are blind to the other reviewer. No production verifier is shipped. No kernel/certificate guarantee is claimed; trusted AST/type/primitive bridges plus pinnedZ3 solver form accepted experiment trust boundary. Root will report solver-latency evidence not total engineering cost or production proof. Current claims G01-G04 numericpayload only: byteexactness all64bitints/eightpositions, decoderintermediates safe all8bytepayloads, roundtrip, orderiff. Allocation/cursor/heap excluded. Syntheticreusehand-modeled only. Lifecycle separate abstractprotocol with unboundedinductivecheck, notruntimecorrespondence.
Initial raw/codec and raw/codec-final incorrectly classified stale control false because harness looked at exitcode; actual stale.json is binding-rejected with noarms. Fixed current run.py reads report. Retained oldruns; final postreview run planned. Armorder in codec-final is balanced; initial codec happened allarithfirst. Two sourcebenign edits pass botharms; wrongorder yieldscounterexampleG01, dependenciesstop. Tests already pass cargo workspace + currentbridge6tests/lifecycle12/subscription15. Conditional kernelwrapper/rangeexport trials NOTtriggered: no state/bounds bottleneck established; reportwillstate deferred. Review code nottheseirrelevantfuturefeatures.


===== experiments/0002.000-verification/codec_terms.py =====
"""Small fail-closed interpreter for the bridge's source-derived integer terms.

This is an experiment translation, not part of Pilot. Symbolic engines supply
operations; concrete execution checks each intermediate just as the selected
integer runtime does. There is no allocation or cursor/frame theorem here.
"""
from __future__ import annotations

import hashlib
import json
from pathlib import Path

MIN_I64 = -(1 << 63)
MAX_I64 = (1 << 63) - 1
SIGN = 1 << 63
BASE = 256


def load_ir(path):
    ir_path = Path(path)
    ir = json.loads(ir_path.read_text())
    if ir.get("schema") != "laser-codec-integer-ir-v1":
        raise ValueError("unsupported integer bridge schema")
    source = ir["source"]
    source_path = Path(source["path"])
    if not source_path.is_absolute():
        source_path = Path.cwd() / source_path
    digest = hashlib.sha256(source_path.read_bytes()).hexdigest()
    recorded = source.get("sha256", source.get("hash"))
    if recorded != digest:
        raise ValueError(f"source/IR hash mismatch: expected {recorded}, actual {digest}")
    if ir["encode"]["tag"] != 2 or ir["decode"]["tag"] != 2:
        raise ValueError("the frozen G01–G04 package requires exact integer tag 2")
    enc = ir["encode"]["loop"]
    dec = ir["decode"]["loop"]
    if (enc["start"], enc["end"], enc["inclusive"]) != (0, 8, False):
        raise ValueError("encoder does not have the frozen complete eight-step bound")
    if (dec["start"], dec["end"], dec["inclusive"]) != (0, 7, False):
        raise ValueError("decoder does not have the frozen complete seven-step bound")
    if ir["decode"]["offset_after_high"] != 1 or ir["decode"]["offset_per_step"] != 1:
        raise ValueError("decoder payload cursor differs from frozen model")
    return ir


def ir_hash(ir):
    return hashlib.sha256(json.dumps(ir, sort_keys=True, separators=(",", ":")).encode()).hexdigest()


def evaluate(expr, env, engine, role, path=()):
    type_name = engine.types.get((role, tuple(path)))
    kind = expr[0]
    if kind == "int":
        return engine.number(expr[1])
    if kind == "var":
        return env[expr[1]]
    if kind == "binary":
        left = evaluate(expr[2], env, engine, role, (*path, 2))
        right = evaluate(expr[3], env, engine, role, (*path, 3))
        return engine.binary(expr[1], left, right, type_name)
    if kind == "cast":
        return engine.cast(expr[1], evaluate(expr[2], env, engine, role, (*path, 2)))
    if kind == "if":
        cond = evaluate(expr[1], env, engine, role, (*path, 1))
        # Both symbolic branches are evaluated. Their guards are conditional.
        return engine.branch(cond, lambda: evaluate(expr[2], env, engine, role, (*path, 2)),
                             lambda: evaluate(expr[3], env, engine, role, (*path, 3)))
    if kind == "index":
        values = env[expr[1][1]]
        index = env[expr[2][1]] if expr[2][0] == "var" else expr[2][1]
        if not isinstance(index, int):
            raise ValueError("only the concrete eight-byte payload cursor is supported")
        return values[index]
    raise ValueError(f"unsupported source expression: {expr!r}")


def encode_terms(ir, n, engine):
    engine.types = node_types(ir)
    terms = []
    for i in range(8):
        env = {"n": n, "i": engine.number(i)}
        env["shift"] = evaluate(ir["encode"]["shift"], env, engine, "encode.shift")
        env["byte"] = evaluate(ir["encode"]["byte"], env, engine, "encode.byte")
        terms.append(evaluate(ir["encode"]["emit"], env, engine, "encode.emit"))
    return terms


def decode_terms(ir, payload, engine):
    engine.types = node_types(ir)
    env = {"input": payload, "offset": 0}
    env["high"] = evaluate(ir["decode"]["high"], env, engine, "decode.high")
    env["n"] = evaluate(ir["decode"]["init"], env, engine, "decode.init")
    env["offset"] += ir["decode"]["offset_after_high"]
    prefixes = [env["n"]]
    for i in range(7):
        env["i"] = engine.number(i)
        env["n"] = evaluate(ir["decode"]["step"], env, engine, "decode.step")
        prefixes.append(env["n"])
        env["offset"] += ir["decode"]["offset_per_step"]
    return env["n"], prefixes


def node_types(ir):
    return {(node["role"], tuple(node["path"])): node["type"] for node in ir["expression_nodes"]}


def integer_bounds(kind):
    if kind == "i64":
        return MIN_I64, MAX_I64
    if kind == "i53":
        return -((1 << 53) - 1), (1 << 53) - 1
    if kind == "size":
        return 0, (1 << 53) - 1
    if kind == "u8":
        return 0, 255
    raise ValueError(f"unsupported or missing integer expression type: {kind}")


class Concrete:
    def number(self, value):
        return value

    def checked(self, value, kind="i64"):
        low, high = integer_bounds(kind)
        if not low <= value <= high:
            raise OverflowError("checked i64 operation")
        return value

    def binary(self, op, left, right, kind):
        if op == "+":
            return self.checked(left + right, kind)
        if op == "-":
            return self.checked(left - right, kind)
        if op == "*":
            return self.checked(left * right, kind)
        if op == ">>":
            if not 0 <= right < {"i64": 64, "i53": 54, "size": 53, "u8": 8}[kind]:
                raise OverflowError("checked shift count")
            return self.checked(left >> right, kind)
        if op == "&":
            return self.checked(left & right, kind)
        if op == "^":
            return self.checked(left ^ right, kind)
        if op == "==":
            return left == right
        if op == ">=":
            return left >= right
        if op == "<":
            return left < right
        raise ValueError(f"unsupported binary operator {op}")

    def cast(self, target, value):
        if target == "i64":
            return self.checked(value)
        if target == "u8" and 0 <= value < 256:
            return value
        raise OverflowError(f"checked {target} cast")

    def branch(self, cond, then, otherwise):
        return then() if cond else otherwise()


def encode_int(ir, n):
    Concrete().checked(n)
    return [ir["encode"]["tag"], *encode_terms(ir, n, Concrete())]


def decode_int(ir, payload):
    if len(payload) != 8 or any(type(x) is not int or not 0 <= x < 256 for x in payload):
        raise ValueError("decoder integer kernel requires exactly eight bytes")
    return decode_terms(ir, payload, Concrete())[0]


===== experiments/0002.000-verification/codec_proofs.py =====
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


def run(ir, arms, seed, timeout_ms):
    started, cpu = time.perf_counter(), time.process_time()
    report = {"schema": "laser-codec-proof-report-v1", "source": ir["source"],
              "ir_sha256": ir_hash(ir), "solver": {"name": "Z3", "version": z3.get_version_string()},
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


===== experiments/0002.000-verification/run.py =====
#!/usr/bin/env python3
"""Run the source-bound codec comparison and its maintenance controls."""
import argparse
import hashlib
import json
import random
import re
import resource
import subprocess
import sys
import tempfile
import time
from pathlib import Path


HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
SOURCE = ROOT / "examples/key_encoder/codec.lsr"


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def invoke(command, log, timeout=600):
    started = time.monotonic()
    before = resource.getrusage(resource.RUSAGE_CHILDREN)
    process = subprocess.Popen(command, cwd=ROOT, stdout=subprocess.PIPE,
                               stderr=subprocess.PIPE, text=True)
    try:
        stdout, stderr = process.communicate(timeout=timeout)
        code = process.returncode
    except subprocess.TimeoutExpired:
        process.kill()
        stdout, stderr = process.communicate()
        stderr += "\nTIMEOUT\n"
        code = 124
    after = resource.getrusage(resource.RUSAGE_CHILDREN)
    log.write_text(stdout)
    log.with_suffix(".stderr.log").write_text(stderr)
    return {"command": [str(part) for part in command], "exit": code,
            "pid": process.pid, "seconds": time.monotonic() - started,
            "cpu_seconds": after.ru_utime + after.ru_stime - before.ru_utime - before.ru_stime,
            "children_maxrss_highwater": after.ru_maxrss,
            "log": log.name}


def binding_matches(ir, source):
    return ir["source"]["sha256"] == digest(source)


def assertion_failed(log):
    records = [json.loads(line) for line in log.read_text().splitlines()]
    return any(r.get("kind") == "test" and r.get("status") == "failed" and
               "E_ASSERT_FAILED" in (r.get("message") or "") for r in records)


def sample_values():
    values = {-(1 << 63), (1 << 63) - 1, -1, 0, 1}
    for bit in range(0, 64, 8):
        for delta in (-1, 0, 1):
            for sign in (-1, 1):
                n = sign * (1 << bit) + delta
                if -(1 << 63) <= n < 1 << 63:
                    values.add(n)
    rng = random.Random(20261023)
    values.update(rng.randrange(-(1 << 63), 1 << 63) for _ in range(32))
    return sorted(values)


def pilot_fixture(ir, codec, directory, mistranslate=False):
    from codec_terms import decode_int, encode_int
    directory.mkdir()
    (directory / "codec.lsr").write_bytes(codec.read_bytes())
    (directory / "package.json").write_text(
        '{"name":"verification-pilot","laser":{"edition":"2026","profile":"systems"}}\n')
    cases = []
    for n in sample_values():
        wire = list(encode_int(ir, n))
        if mistranslate and n == -1:
            # Simulate a translator using truncating division for arithmetic shift.
            wire[1] = 128
        cases.append("(" + str(n) + ", [" + ", ".join(map(str, wire)) + "])")
    rng = random.Random(701)
    payloads = [[0] * 8, [255] * 8, [128] + [0] * 7]
    payloads += [[rng.randrange(256) for _ in range(8)] for _ in range(32)]
    decoder_checks = []
    for payload in payloads:
        expected = decode_int(ir, payload)
        wire = [ir["decode"]["tag"]] + payload
        decoder_checks.append("  assert decode([" + ", ".join(map(str, wire)) +
                              "]) == Some([Value.Int(" + str(expected) + ")])")
    source = '''#[profile(systems)]
test "source-derived integer model agrees with Pilot samples" {
  let cases: List<(i64, List<u8>)> = [CASES]
  for (number, expected) in cases {
    let mut actual: List<u8> = List.empty()
    encode([Value.Int(number)], actual)
    assert actual == expected
    assert decode(actual) == Some([Value.Int(number)])
  }
DECODER
}
'''.replace("CASES", ", ".join(cases)).replace("DECODER", "\n".join(decoder_checks))
    (directory / "model_tests.lsr").write_text(source)
    return {"integer_cases": len(cases), "payload_cases": len(payloads),
            "seed": 20261023, "payload_seed": 701}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", type=Path, default=HERE / "raw" / "codec")
    parser.add_argument("--timeout-ms", type=int, default=5000)
    parser.add_argument("--seeds", default="17,29,43")
    args = parser.parse_args()
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=True)
    started = time.monotonic()
    result = {"source_sha256": digest(SOURCE), "seeds": args.seeds,
              "timeout_ms": args.timeout_ms, "runs": [], "controls": {}}
    build = invoke(["cargo", "build", "--manifest-path", str(HERE / "bridge/Cargo.toml")],
                   output / "bridge-build.log")
    result["bridge_build"] = build
    if build["exit"]:
        raise SystemExit("bridge build failed; see " + str(output / "bridge-build.log"))
    original = SOURCE.read_text()
    variants = {
        "original": original,
        "rename": re.sub(r"\bshift\b", "shift_bits", original),
        "reassociate": original.replace("((7 - i) * 8)", "(56 - i * 8)"),
        "wrong_order": original.replace("((7 - i) * 8)", "(i * 8)"),
        "unsupported_effect": original.replace("let byte = n >> shift & 255",
                                                "out.push(99)\n          let byte = n >> shift & 255"),
    }
    assert all(text != original for name, text in variants.items() if name != "original")
    extraction = {}
    for name, text in variants.items():
        source = output / (name + ".lsr")
        source.write_text(text)
        path = output / (name + ".ir.json")
        record = invoke([sys.executable, str(HERE / "bridge/extract.py"), str(source)],
                        output / (name + ".extract.log"))
        extraction[name] = record
        if not record["exit"]:
            ir = json.loads((output / record["log"]).read_text())
            path.write_text(json.dumps(ir, indent=2) + "\n")
            if not binding_matches(ir, source):
                raise RuntimeError("source binding failed for " + name)
    result["extraction"] = extraction
    original_ir = json.loads((output / "original.ir.json").read_text())
    result["controls"]["stale_source_binding"] = {
        "detected": not binding_matches(original_ir, output / "wrong_order.lsr"),
        "mechanism": "SHA256 of exact source bytes differs; not a translation proof"}
    stale = json.loads(json.dumps(original_ir))
    stale["source"]["path"] = str(output / "wrong_order.lsr")
    (output / "stale.ir.json").write_text(json.dumps(stale, indent=2) + "\n")
    stale_run = invoke([sys.executable, str(HERE / "codec_proofs.py"), "--ir",
                        str(output / "stale.ir.json"), "--output", str(output / "stale.json")],
                       output / "stale.log")
    stale_report = json.loads((output / "stale.json").read_text())
    result["controls"]["stale_source_binding"].update(
        stale_run, detected=stale_report.get("status") == "binding-rejected" and
        "hash mismatch" in stale_report.get("error", "") and not stale_report.get("arms"))
    result["controls"]["unsupported_effect"] = {"detected": extraction["unsupported_effect"]["exit"] != 0}
    seeds = [int(s) for s in args.seeds.split(",")]
    paired = [("original", seed) for seed in seeds]
    paired += [(variant, seeds[0]) for variant in ("rename", "reassociate", "wrong_order")]
    rng = random.Random(91)
    rng.shuffle(paired)
    for trial, (variant, seed) in enumerate(paired):
        if extraction[variant]["exit"]:
            result["runs"].append({"variant": variant, "seed": seed, "status": "bridge-rejected"})
            continue
        stem = variant + "-" + str(seed)
        arms = ["arithmetic", "bitvector"]
        if trial % 2:
            arms.reverse()
        command = [sys.executable, str(HERE / "codec_proofs.py"), "--ir",
                   str(output / (variant + ".ir.json")), "--output", str(output / (stem + ".json")),
                   "--arms", ",".join(arms), "--seed", str(seed),
                   "--timeout-ms", str(args.timeout_ms)]
        run = invoke(command, output / (stem + ".log"), timeout=600)
        run.update({"variant": variant, "seed": seed, "arms": arms,
                    "result": stem + ".json"})
        result["runs"].append(run)
        print(json.dumps(run), flush=True)
    pilot = {}
    with tempfile.TemporaryDirectory(prefix="laser-verification-fixtures-") as temp:
        for variant in ("original", "rename", "reassociate"):
            if extraction[variant]["exit"]:
                continue
            ir = json.loads((output / (variant + ".ir.json")).read_text())
            directory = Path(temp) / variant
            cases = pilot_fixture(ir, output / (variant + ".lsr"), directory)
            run = invoke([str(ROOT / "target/debug/laser"), "test", str(directory)],
                         output / (variant + ".pilot.log"))
            pilot[variant] = dict(run, **cases)
        directory = Path(temp) / "mistranslated"
        pilot_fixture(original_ir, SOURCE, directory, mistranslate=True)
        run = invoke([str(ROOT / "target/debug/laser"), "test", str(directory)],
                     output / "mistranslation.pilot.log")
        result["controls"]["mistranslated_model"] = dict(run, detected=assertion_failed(output / run["log"]),
                                                         witness=-1)
    result["pilot_differential"] = pilot
    result["seconds"] = time.monotonic() - started
    result["tool_hashes"] = {str(p.relative_to(HERE)): digest(p) for p in
                             list(HERE.glob("codec*.py")) + [Path(__file__).resolve()]}
    (output / "summary.json").write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps({"summary": str(output / "summary.json"), "seconds": result["seconds"]}))


if __name__ == "__main__":
    main()


===== experiments/0002.000-verification/lifecycle.py =====
"""G11/G12 protocol experiment; deliberately not a translation of the runtime."""

# @ref LLP 0002.000#p067 — lifecycle safety and eventual retirement are distinct claims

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
    result = dict(experiment="LLP 0002.000 G11/G12", python=platform.python_version(),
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


===== experiments/0002.000-verification/bridge/src/main.rs =====
//! @ref LLP 0002.000#62-baselines-edits-and-measurements — retain actual source terms
//! and checked intermediates; extraction remains an explicit trust boundary.

use laser_core::{FileId, Json, Span, diag::Diagnostics};
use laser_sema::{Tables, Ty};
use laser_syntax::ast::*;
use std::{collections::BTreeMap, io::Read};

type R<T> = Result<T, String>;

fn require(ok: bool, message: &str) -> R<()> {
    if ok { Ok(()) } else { Err(message.to_string()) }
}
fn object(entries: Vec<(&str, Json)>) -> Json {
    let mut value = Json::object();
    for (key, entry) in entries {
        value.set(key, entry);
    }
    value
}
fn array(entries: Vec<Json>) -> Json {
    Json::Array(entries)
}
fn string(value: &str) -> Json {
    Json::from(value)
}
fn span(value: Span) -> Json {
    array(vec![value.start.into(), value.end.into()])
}
fn path_name(path: &Path) -> R<String> {
    require(
        path.segments.iter().all(|s| s.args.is_empty()),
        "generic expression paths unsupported",
    )?;
    Ok(path
        .segments
        .iter()
        .map(|s| s.name.name.as_str())
        .collect::<Vec<_>>()
        .join("."))
}
fn expr_name(expr: &Expr) -> R<String> {
    match &expr.kind {
        ExprKind::Path(path) => path_name(path),
        ExprKind::Field { base, name } => Ok(format!("{}.{}", expr_name(base)?, name.name)),
        _ => Err("expected a plain name".into()),
    }
}
fn is_name(expr: &Expr, name: &str) -> bool {
    expr_name(expr).is_ok_and(|p| p == name)
}
fn binding(pattern: &Pattern) -> R<&str> {
    match &pattern.kind {
        PatternKind::Binding { name, sub: None } => Ok(&name.name),
        _ => Err("expected a single unqualified binding".into()),
    }
}
fn variant<'a>(pattern: &'a Pattern, expected: &str, fields: usize) -> R<Vec<&'a str>> {
    match &pattern.kind {
        PatternKind::Path(path) if fields == 0 => {
            require(path_name(path)? == expected, "unexpected enum arm pattern")?;
            Ok(vec![])
        }
        PatternKind::TupleStruct { path, fields: pats } => {
            require(
                path_name(path)? == expected && pats.len() == fields,
                "unexpected enum arm pattern",
            )?;
            pats.iter().map(binding).collect()
        }
        _ => Err("unexpected enum arm pattern".into()),
    }
}
fn type_name(ty: &Type) -> R<String> {
    match &ty.kind {
        TypeKind::Path(path) => {
            let mut parts = vec![];
            for part in &path.segments {
                let mut name = part.name.name.clone();
                if !part.args.is_empty() {
                    name.push('<');
                    name.push_str(
                        &part
                            .args
                            .iter()
                            .map(type_name)
                            .collect::<R<Vec<_>>>()?
                            .join(","),
                    );
                    name.push('>');
                }
                parts.push(name);
            }
            Ok(parts.join("."))
        }
        TypeKind::View {
            mutable: false,
            elem,
        } => Ok(format!("[]{}", type_name(elem)?)),
        TypeKind::Tuple(types) if types.is_empty() => Ok("()".into()),
        _ => Err("unsupported runtime type syntax".into()),
    }
}
fn block(expr: &Expr) -> R<&Block> {
    match &expr.kind {
        ExprKind::Block(body) => Ok(body),
        _ => Err("expected block".into()),
    }
}
fn expression(stmt: &Stmt) -> R<&Expr> {
    match &stmt.kind {
        StmtKind::Expr(expr) => Ok(expr),
        _ => Err("expected expression statement".into()),
    }
}
fn one_expression(body: &Block) -> R<&Expr> {
    require(
        body.stmts.len() == 1,
        "extra/missing statement in expression block",
    )?;
    expression(&body.stmts[0])
}
fn let_binding<'a>(
    stmt: &'a Stmt,
    mutable: bool,
    annotation: Option<&str>,
) -> R<(&'a str, &'a Expr)> {
    match &stmt.kind {
        StmtKind::Let {
            mutable: actual,
            pat,
            ty,
            init,
        } => {
            require(*actual == mutable, "unexpected binding mutability")?;
            require(
                ty.as_ref().map(type_name).transpose()?.as_deref() == annotation,
                "unexpected binding type annotation",
            )?;
            Ok((binding(pat)?, init))
        }
        _ => Err("expected let binding".into()),
    }
}
fn literal(expr: &Expr) -> R<u32> {
    match &expr.kind {
        ExprKind::Lit(Lit::Int(value)) => u32::try_from(*value)
            .map_err(|_| "literal outside bridge's u32 literal fragment".into()),
        _ => Err("expected integer literal".into()),
    }
}
fn push<'a>(expr: &'a Expr, receiver_name: &str) -> R<&'a Expr> {
    match &expr.kind {
        ExprKind::MethodCall {
            receiver,
            method,
            turbofish,
            args,
        } => {
            require(
                is_name(receiver, receiver_name)
                    && method.name == "push"
                    && turbofish.is_empty()
                    && args.len() == 1,
                "expected one ordinary push to the selected output",
            )?;
            Ok(&args[0])
        }
        _ => Err("expected push statement".into()),
    }
}
fn call<'a>(expr: &'a Expr, expected: &str, count: usize) -> R<&'a [Expr]> {
    match &expr.kind {
        ExprKind::Call { callee, args } if is_name(callee, expected) && args.len() == count => {
            Ok(args)
        }
        _ => Err(format!("expected {expected} call with {count} arguments")),
    }
}
fn for_loop(expr: &Expr) -> R<(&str, &Expr, &Block)> {
    match &expr.kind {
        ExprKind::For {
            label: None,
            pat,
            iter,
            body,
        } => Ok((binding(pat)?, iter, body)),
        _ => Err("expected unlabeled for loop".into()),
    }
}
fn match_arms(expr: &Expr) -> R<(&Expr, &[Arm])> {
    match &expr.kind {
        ExprKind::Match { scrutinee, arms } => {
            require(
                arms.iter().all(|arm| arm.guard.is_none()),
                "match guards unsupported",
            )?;
            Ok((scrutinee, arms))
        }
        _ => Err("expected match".into()),
    }
}
fn add_assign<'a>(stmt: &'a Stmt, target_name: &str) -> R<&'a Expr> {
    match &stmt.kind {
        StmtKind::Assign {
            target,
            op: Some(BinOp::Add),
            value,
        } if is_name(target, target_name) => Ok(value),
        _ => Err("expected selected cursor += expression".into()),
    }
}
fn empty_call(expr: &Expr, name: &str) -> R<()> {
    if call(expr, name, 0).is_ok() {
        return Ok(());
    }
    match &expr.kind {
        ExprKind::MethodCall {
            receiver,
            method,
            turbofish,
            args,
        } => require(
            format!("{}.{}", expr_name(receiver)?, method.name) == name
                && turbofish.is_empty()
                && args.is_empty(),
            "expected empty constructor",
        ),
        _ => Err("expected empty constructor".into()),
    }
}
fn return_none(expr: &Expr) -> R<()> {
    match &expr.kind {
        ExprKind::Return(Some(value)) => require(is_name(value, "None"), "expected return None"),
        _ => Err("expected return None".into()),
    }
}

struct Extractor<'a> {
    tables: &'a Tables,
    names: BTreeMap<String, String>,
    nodes: Vec<Json>,
}
impl<'a> Extractor<'a> {
    fn new(tables: &'a Tables) -> Self {
        Self {
            tables,
            names: BTreeMap::new(),
            nodes: vec![],
        }
    }
    fn bind(&mut self, source: &str, normalized: &str) -> R<()> {
        require(
            !self.names.contains_key(source),
            "shadowing/duplicate selected bindings unsupported",
        )?;
        self.names.insert(source.into(), normalized.into());
        Ok(())
    }
    fn unbind(&mut self, source: &str) {
        self.names.remove(source);
    }
    fn ty(&self, expr: &Expr) -> R<String> {
        match self.tables.ty(expr.id) {
            Some(Ty::Int(kind)) => Ok(kind.name().into()),
            Some(Ty::Bool) => Ok("bool".into()),
            Some(Ty::View { .. }) => Ok("[]u8".into()),
            other => Err(format!("non-numeric selected expression type: {other:?}")),
        }
    }
    fn expr(&mut self, expr: &Expr, role: &str) -> R<Json> {
        self.expr_at(expr, role, vec![])
    }
    fn child(&mut self, expr: &Expr, role: &str, path: &[usize], index: usize) -> R<Json> {
        let mut child = path.to_vec();
        child.push(index);
        self.expr_at(expr, role, child)
    }
    fn expr_at(&mut self, expr: &Expr, role: &str, path: Vec<usize>) -> R<Json> {
        let ty = self.ty(expr)?;
        self.nodes.push(object(vec![
            ("role", role.into()),
            ("path", array(path.iter().map(|i| (*i).into()).collect())),
            ("ast_node_id", expr.id.0.into()),
            ("type", ty.into()),
            ("span", span(expr.span)),
        ]));
        match &expr.kind {
            ExprKind::Lit(Lit::Int(_)) => Ok(array(vec![string("int"), literal(expr)?.into()])),
            ExprKind::Path(path_expr) => {
                let source_name = path_name(path_expr)?;
                let normalized = self
                    .names
                    .get(&source_name)
                    .ok_or_else(|| format!("unbound selected name {source_name}"))?;
                Ok(array(vec![string("var"), normalized.as_str().into()]))
            }
            ExprKind::Binary { op, lhs, rhs }
                if matches!(
                    op,
                    BinOp::Add
                        | BinOp::Sub
                        | BinOp::Mul
                        | BinOp::Shr
                        | BinOp::BitAnd
                        | BinOp::BitXor
                        | BinOp::Eq
                        | BinOp::Ne
                        | BinOp::Lt
                        | BinOp::Le
                        | BinOp::Gt
                        | BinOp::Ge
                ) =>
            {
                Ok(array(vec![
                    string("binary"),
                    op.symbol().into(),
                    self.child(lhs, role, &path, 2)?,
                    self.child(rhs, role, &path, 3)?,
                ]))
            }
            ExprKind::Cast { expr: inner, ty } => {
                let dest = type_name(ty)?;
                require(
                    matches!(dest.as_str(), "i64" | "u8"),
                    "unsupported selected cast target",
                )?;
                Ok(array(vec![
                    string("cast"),
                    dest.into(),
                    self.child(inner, role, &path, 2)?,
                ]))
            }
            ExprKind::If {
                cond,
                then,
                else_: Some(other),
            } => Ok(array(vec![
                string("if"),
                self.child(cond, role, &path, 1)?,
                self.child(one_expression(then)?, role, &path, 2)?,
                self.child(one_expression(block(other)?)?, role, &path, 3)?,
            ])),
            ExprKind::Index { base, index } => {
                let base_name = expr_name(base)?;
                require(
                    self.names.get(&base_name).map(String::as_str) == Some("input"),
                    "only input indexing is supported",
                )?;
                Ok(array(vec![
                    string("index"),
                    self.child(base, role, &path, 1)?,
                    self.child(index, role, &path, 2)?,
                ]))
            }
            ExprKind::MethodCall {
                receiver,
                method,
                turbofish,
                args,
            } => {
                let receiver_name = expr_name(receiver)?;
                require(
                    self.names.get(&receiver_name).map(String::as_str) == Some("input")
                        && method.name == "len"
                        && args.is_empty()
                        && turbofish.is_empty(),
                    "effectful/unknown selected method call unsupported",
                )?;
                Ok(array(vec![
                    string("len"),
                    self.child(receiver, role, &path, 1)?,
                ]))
            }
            _ => Err(format!(
                "unsupported selected expression at byte {}",
                expr.span.start
            )),
        }
    }
    fn range(&mut self, iter: &Expr, role: &str) -> R<Json> {
        match &iter.kind {
            ExprKind::Range { lo, hi, inclusive } => Ok(object(vec![
                ("start", literal(lo)?.into()),
                ("end", literal(hi)?.into()),
                ("inclusive", (*inclusive).into()),
                ("var", "i".into()),
                ("bound_type", self.ty(lo)?.into()),
                ("start_expr", self.expr(lo, &format!("{role}.start"))?),
                ("end_expr", self.expr(hi, &format!("{role}.end"))?),
            ])),
            _ => Err("selected loop requires literal bounded range".into()),
        }
    }
}

fn validate_attrs(item: &Item, enum_item: bool) -> R<()> {
    for attr in &item.attrs {
        match attr.name.name.as_str() {
            "id" => require(
                matches!(attr.args.as_slice(), [AttrArg::Str(_, _)]),
                "malformed id attribute",
            )?,
            "derive" if enum_item => {
                let names = attr
                    .args
                    .iter()
                    .map(|arg| match arg {
                        AttrArg::Ident(i) => Ok(i.name.as_str()),
                        _ => Err("unsupported derive argument".to_string()),
                    })
                    .collect::<R<Vec<_>>>()?;
                require(names == ["Eq", "Ord", "Clone"], "unexpected enum derives")?;
            }
            _ => return Err("unsupported attribute may alter runtime meaning".into()),
        }
    }
    Ok(())
}
fn validate_function<'a>(
    item: &'a Item,
    types: &[(&str, ParamMode)],
    ret: Option<&str>,
) -> R<&'a FnDecl> {
    validate_attrs(item, false)?;
    let ItemKind::Fn(function) = &item.kind else {
        return Err("expected function".into());
    };
    require(
        item.is_pub
            && !function.is_async
            && function.generics.is_empty()
            && function.self_param.is_none()
            && function.uses.is_empty()
            && function.requires.is_empty()
            && function.ensures.is_empty(),
        "unsupported function envelope",
    )?;
    require(
        function.params.len() == types.len(),
        "unexpected function parameter count",
    )?;
    for (param, (ty, mode)) in function.params.iter().zip(types) {
        require(
            param.mode == *mode && type_name(&param.ty)? == *ty && param.attrs.is_empty(),
            "unexpected function parameter type/mode",
        )?;
    }
    require(
        function.ret.as_ref().map(type_name).transpose()?.as_deref() == ret,
        "unexpected function return type",
    )?;
    let effects = function
        .effects
        .as_ref()
        .ok_or("explicit effects required")?;
    require(
        effects.plus.is_empty()
            && effects
                .effects
                .iter()
                .map(|x| x.name.as_str())
                .collect::<Vec<_>>()
                == ["alloc", "trap"],
        "unexpected declared effects",
    )?;
    Ok(function)
}
fn function_body(function: &FnDecl) -> R<&Block> {
    match &function.body {
        FnBody::Block(body) => Ok(body),
        _ => Err("function body unavailable".into()),
    }
}
fn encode(item: &Item, tables: &Tables) -> R<(Json, Vec<Json>)> {
    let f = validate_function(
        item,
        &[
            ("[]Value", ParamMode::Default),
            ("List<u8>", ParamMode::Inout),
        ],
        None,
    )?;
    let input = &f.params[0].name.name;
    let out = &f.params[1].name.name;
    let (value, iter, outer) = for_loop(one_expression(function_body(f)?)?)?;
    require(is_name(iter, input), "encoder outer iteration changed")?;
    let (scrutinee, arms) = match_arms(one_expression(outer)?)?;
    require(
        is_name(scrutinee, value) && arms.len() == 4,
        "encoder outer dispatch changed",
    )?;
    variant(&arms[0].pat, "Value.Null", 0)?;
    variant(&arms[1].pat, "Value.Bool", 1)?;
    let integer = variant(&arms[2].pat, "Value.Int", 1)?[0];
    variant(&arms[3].pat, "Value.String", 1)?;
    let body = block(&arms[2].body)?;
    require(
        body.stmts.len() == 2,
        "extra/missing statement in integer encoder branch",
    )?;
    let tag_expr = push(expression(&body.stmts[0])?, out)?;
    let tag = literal(tag_expr)?;
    let (index, iter, kernel) = for_loop(expression(&body.stmts[1])?)?;
    require(
        kernel.stmts.len() == 3,
        "extra/missing statement in encoder loop",
    )?;
    let mut ex = Extractor::new(tables);
    ex.bind(input, "values")?;
    ex.bind(out, "out")?;
    ex.bind(value, "value")?;
    ex.bind(integer, "n")?;
    let tag_ir = ex.expr(tag_expr, "encode.tag")?;
    let loop_ir = ex.range(iter, "encode.loop")?;
    ex.bind(index, "i")?;
    let (shift_name, shift_expr) = let_binding(&kernel.stmts[0], false, None)?;
    let shift = ex.expr(shift_expr, "encode.shift")?;
    require(ex.ty(shift_expr)? == "i64", "encoder shift must be i64")?;
    ex.bind(shift_name, "shift")?;
    let (byte_name, byte_expr) = let_binding(&kernel.stmts[1], false, None)?;
    let byte = ex.expr(byte_expr, "encode.byte")?;
    require(
        ex.ty(byte_expr)? == "i64",
        "encoder byte intermediate must be i64",
    )?;
    ex.bind(byte_name, "byte")?;
    let emit_expr = push(expression(&kernel.stmts[2])?, out)?;
    require(ex.ty(emit_expr)? == "u8", "encoder emission must be u8")?;
    let emit = ex.expr(emit_expr, "encode.emit")?;
    Ok((
        object(vec![
            ("tag", tag.into()),
            ("tag_expr", tag_ir),
            ("loop", loop_ir),
            ("shift", shift),
            ("byte", byte),
            ("emit", emit),
            (
                "operation_order",
                array(
                    ["tag", "loop:shift", "loop:byte", "loop:emit"]
                        .map(string)
                        .to_vec(),
                ),
            ),
            ("selected_span", span(body.span)),
            (
                "parameters",
                object(vec![
                    ("values", "[]Value".into()),
                    ("out", "inout List<u8>".into()),
                    ("n", "i64".into()),
                ]),
            ),
        ]),
        ex.nodes,
    ))
}
fn decode(item: &Item, tables: &Tables) -> R<(Json, Vec<Json>)> {
    let f = validate_function(
        item,
        &[("[]u8", ParamMode::Default)],
        Some("Option<List<Value>>"),
    )?;
    let input = &f.params[0].name.name;
    let outer = function_body(f)?;
    require(
        outer.stmts.len() == 4,
        "extra/missing statement in decoder envelope",
    )?;
    let (values, values_init) = let_binding(&outer.stmts[0], true, Some("List<Value>"))?;
    empty_call(values_init, "List.empty")?;
    let (offset, offset_init) = let_binding(&outer.stmts[1], true, Some("size"))?;
    let (condition, while_body) = match &expression(&outer.stmts[2])?.kind {
        ExprKind::While {
            label: None,
            cond,
            body,
        } => (cond.as_ref(), body),
        _ => return Err("expected decoder while loop".into()),
    };
    require(
        while_body.stmts.len() == 3,
        "extra/missing statement in decoder dispatch",
    )?;
    let (tag_name, tag_read) = let_binding(&while_body.stmts[0], false, None)?;
    let after_tag = add_assign(&while_body.stmts[1], offset)?;
    let (tag_expr, arms) = match_arms(expression(&while_body.stmts[2])?)?;
    require(
        is_name(tag_expr, tag_name) && arms.len() == 5,
        "decoder dispatch changed",
    )?;
    for (arm, expected) in arms[..4].iter().zip(0..4u128) {
        require(
            matches!(arm.pat.kind, PatternKind::Lit(Lit::Int(value)) if value == expected),
            "decoder tag arms changed",
        )?;
    }
    require(
        matches!(arms[4].pat.kind, PatternKind::Wild),
        "decoder fallback changed",
    )?;
    return_none(&arms[4].body)?;
    let tail_args = call(expression(&outer.stmts[3])?, "Some", 1)?;
    require(is_name(&tail_args[0], values), "decoder completion changed")?;
    let mut ex = Extractor::new(tables);
    ex.bind(input, "input")?;
    ex.bind(values, "values")?;
    ex.bind(offset, "offset")?;
    let condition_ir = ex.expr(condition, "decode.envelope.while")?;
    let expected_cond = array(vec![
        string("binary"),
        string("<"),
        array(vec![string("var"), string("offset")]),
        array(vec![
            string("len"),
            array(vec![string("var"), string("input")]),
        ]),
    ]);
    require(
        condition_ir == expected_cond,
        "decoder while condition changed",
    )?;
    let tag_read_ir = ex.expr(tag_read, "decode.envelope.tag_read")?;
    require(
        tag_read_ir
            == array(vec![
                string("index"),
                array(vec![string("var"), string("input")]),
                array(vec![string("var"), string("offset")]),
            ]),
        "decoder tag read changed",
    )?;
    let offset_init_ir = ex.expr(offset_init, "decode.envelope.offset_init")?;
    require(
        literal(offset_init)? == 0 && literal(after_tag)? == 1,
        "decoder initial cursor/tag advance changed",
    )?;
    let after_tag_ir = ex.expr(after_tag, "decode.envelope.offset_after_tag")?;
    let PatternKind::Lit(Lit::Int(tag_value)) = &arms[2].pat.kind else {
        return Err("expected literal selected tag".into());
    };
    let tag_value = u32::try_from(*tag_value).map_err(|_| "selected tag out of range")?;
    let body = block(&arms[2].body)?;
    require(
        body.stmts.len() == 6,
        "extra/missing statement in integer decoder branch",
    )?;
    let guard = expression(&body.stmts[0])?;
    let guard_condition = match &guard.kind {
        ExprKind::If {
            cond,
            then,
            else_: None,
        } => {
            return_none(one_expression(then)?)?;
            cond.as_ref()
        }
        _ => return Err("expected fail-closed truncation check".into()),
    };
    let required_remaining = match &guard_condition.kind {
        ExprKind::Binary {
            op: BinOp::Lt,
            lhs,
            rhs,
        } => {
            let ExprKind::Binary {
                op: BinOp::Sub,
                lhs: len,
                rhs: cursor,
            } = &lhs.kind
            else {
                return Err("truncation check shape changed".into());
            };
            require(is_name(cursor, offset), "truncation cursor changed")?;
            let len_ir = ex.expr(len, "decode.remaining_length")?;
            require(
                len_ir
                    == array(vec![
                        string("len"),
                        array(vec![string("var"), string("input")]),
                    ]),
                "truncation length changed",
            )?;
            literal(rhs)?
        }
        _ => return Err("truncation comparison changed".into()),
    };
    let check = ex.expr(guard_condition, "decode.check")?;
    let (high_name, high_expr) = let_binding(&body.stmts[1], false, None)?;
    require(ex.ty(high_expr)? == "i64", "decoder high must be i64")?;
    let high = ex.expr(high_expr, "decode.high")?;
    ex.bind(high_name, "high")?;
    let (n_name, init_expr) = let_binding(&body.stmts[2], true, Some("i64"))?;
    let init = ex.expr(init_expr, "decode.init")?;
    ex.bind(n_name, "n")?;
    let after_high_expr = add_assign(&body.stmts[3], offset)?;
    let offset_after_high = literal(after_high_expr)?;
    let offset_after_high_ir = ex.expr(after_high_expr, "decode.offset_after_high")?;
    let (index, iter, kernel) = for_loop(expression(&body.stmts[4])?)?;
    let loop_ir = ex.range(iter, "decode.loop")?;
    ex.bind(index, "i")?;
    require(
        kernel.stmts.len() == 2,
        "extra/missing statement in decoder loop",
    )?;
    let step_expr = match &kernel.stmts[0].kind {
        StmtKind::Assign {
            target,
            op: None,
            value,
        } if is_name(target, n_name) => value,
        _ => return Err("decoder accumulator assignment changed".into()),
    };
    let step = ex.expr(step_expr, "decode.step")?;
    let per_step_expr = add_assign(&kernel.stmts[1], offset)?;
    let offset_per_step = literal(per_step_expr)?;
    let per_step_ir = ex.expr(per_step_expr, "decode.offset_per_step")?;
    ex.unbind(index);
    let output = push(expression(&body.stmts[5])?, values)?;
    let payload = call(output, "Value.Int", 1)?;
    require(
        is_name(&payload[0], n_name),
        "decoder result payload changed",
    )?;
    Ok((
        object(vec![
            ("tag", tag_value.into()),
            ("required_remaining", required_remaining.into()),
            ("check", check),
            ("high", high),
            ("init", init),
            ("offset_after_high", offset_after_high.into()),
            ("loop", loop_ir),
            ("step", step),
            ("offset_per_step", offset_per_step.into()),
            ("offset_after_high_expr", offset_after_high_ir),
            ("offset_per_step_expr", per_step_ir),
            (
                "operation_order",
                array(
                    [
                        "check:return_None_if_true",
                        "high",
                        "init",
                        "offset_after_high",
                        "loop:step",
                        "loop:offset_per_step",
                        "push:Value.Int(n)",
                    ]
                    .map(string)
                    .to_vec(),
                ),
            ),
            (
                "envelope",
                object(vec![
                    ("offset_init", offset_init_ir),
                    ("while", condition_ir),
                    ("tag_read", tag_read_ir),
                    ("offset_after_tag", after_tag_ir),
                    ("completion", "Some(values)".into()),
                ]),
            ),
            ("selected_span", span(body.span)),
            (
                "parameters",
                object(vec![
                    ("input", "[]u8".into()),
                    ("offset", "size".into()),
                    ("n", "i64".into()),
                ]),
            ),
        ]),
        ex.nodes,
    ))
}

fn extract(path: &str, source: &str) -> R<Json> {
    let mut diagnostics = Diagnostics::new();
    let (file, _) = laser_syntax::parse_file(FileId(0), source, 0, &mut diagnostics);
    require(
        diagnostics.items.is_empty(),
        &format!("parser diagnostics: {:?}", diagnostics.items),
    )?;
    let profile = file.profile.as_ref().ok_or("systems profile required")?;
    require(
        profile.name.name == "profile"
            && matches!(profile.args.as_slice(), [AttrArg::Ident(i)] if i.name == "systems"),
        "unexpected source profile",
    )?;
    require(
        file.items.len() == 3,
        "only the original enum and two functions are supported; extra items may shadow primitive names",
    )?;
    let enum_item = &file.items[0];
    validate_attrs(enum_item, true)?;
    let ItemKind::Enum(value_enum) = &enum_item.kind else {
        return Err("expected Value enum first".into());
    };
    require(
        enum_item.is_pub
            && value_enum.name.name == "Value"
            && value_enum.generics.is_empty()
            && value_enum.variants.len() == 4,
        "Value enum changed",
    )?;
    for (variant, (name, expected_type)) in value_enum.variants.iter().zip([
        ("Null", None),
        ("Bool", Some("bool")),
        ("Int", Some("i64")),
        ("String", Some("string")),
    ]) {
        require(
            variant.name.name == name,
            "Value variant names/order changed",
        )?;
        match (&variant.payload, expected_type) {
            (VariantPayload::Unit, None) => {}
            (VariantPayload::Tuple(types), Some(expected)) if types.len() == 1 => require(
                type_name(&types[0])? == expected,
                "Value payload runtime type changed",
            )?,
            _ => return Err("Value payload shape changed".into()),
        }
    }
    require(
        file.items[1].name().is_some_and(|n| n.name == "encode")
            && file.items[2].name().is_some_and(|n| n.name == "decode"),
        "expected unique encode and decode declarations",
    )?;
    let tables = laser_sema::check_package(std::slice::from_ref(&file), &mut diagnostics);
    require(
        !diagnostics.has_errors(),
        &format!("semantic diagnostics: {:?}", diagnostics.items),
    )?;
    let (encode, mut nodes) =
        encode(&file.items[1], &tables).map_err(|e| format!("encode: {e}"))?;
    let (decode, decode_nodes) =
        decode(&file.items[2], &tables).map_err(|e| format!("decode: {e}"))?;
    nodes.extend(decode_nodes);
    Ok(object(vec![
        ("schema", "laser-codec-integer-ir-v1".into()),
        ("source", object(vec![("path", path.into()), ("bytes", source.len().into()), ("hash_bound_externally", true.into())])),
        ("encode", encode), ("decode", decode), ("expression_nodes", array(nodes)),
        ("scope", array([
            "G01-G04 numeric integer-payload claims only, conditional on valid buffer offsets and successful allocation",
            "Integer encode branch and decode tag-2 branch statements/order checked exhaustively; function signatures and dispatch envelopes checked",
            "Other Null/Bool/String/tag arm bodies typechecked but not translated or claimed; input-list/whole-decoder traversal not modeled",
            "No general heap, prefix frame, cursor safety, allocation failure, or truncated-input theorem (G05-G08 not run)",
        ].map(string).to_vec())),
        ("trust", array([
            "This JSON is a trusted source-to-model translation, not a proved correspondence theorem",
            "laser-syntax parser, laser-sema types, bridge validation/serialization, Python SHA256 binding, Pilot primitive model remain trusted",
            "Checked arithmetic and casts follow crates/laser-pilot/src/numbers.rs and eval/expr.rs; exact source AST expression order retained",
            "Mathematical proof interpretation must preserve every checked intermediate and typed operation, including cast and shift guards",
        ].map(string).to_vec())),
    ]))
}
fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let result = (|| {
        require(
            args.len() == 1 || (args.len() == 2 && args[1] == "--stdin"),
            "usage: codec-bridge SOURCE.lsr [--stdin]",
        )?;
        let mut source = String::new();
        if args.len() == 2 {
            std::io::stdin()
                .read_to_string(&mut source)
                .map_err(|e| e.to_string())?;
        } else {
            source = std::fs::read_to_string(&args[0]).map_err(|e| e.to_string())?;
        }
        extract(&args[0], &source)
    })();
    match result {
        Ok(ir) => println!("{}", ir.to_string_compact()),
        Err(error) => {
            eprintln!("unsupported extraction: {error}");
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests;


===== experiments/0002.000-verification/bridge/extract.py =====
#!/usr/bin/env python3
"""Bind the exact stdin bytes consumed by the Rust AST bridge to SHA256."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys


def main():
    if len(sys.argv) != 2:
        raise SystemExit("usage: extract.py SOURCE.lsr")
    path = Path(sys.argv[1])
    source = path.read_bytes()
    binary = Path(__file__).resolve().parent / "target/debug/codec-bridge"
    result = subprocess.run([str(binary), str(path), "--stdin"], input=source,
                            capture_output=True)
    if result.returncode:
        sys.stderr.buffer.write(result.stderr)
        raise SystemExit(result.returncode)
    ir = json.loads(result.stdout)
    ir["source"]["sha256"] = hashlib.sha256(source).hexdigest()
    print(json.dumps(ir, sort_keys=True, separators=(",", ":")))


if __name__ == "__main__":
    main()


===== experiments/0002.000-verification/bridge/BRIDGE.md =====
# Integer codec source bridge

[observed] This experiment translates the selected integer paths in
`examples/key_encoder/codec.lsr` through the repository's actual `laser-syntax`
parser and `laser-sema` checker. It adds no production compiler feature or gate.
Its scope follows [LLP 0002.000 §6.2](../../../llp/0002.000-cheaper-formal-verification.research.md#62-baselines-edits-and-measurements).

Build and extract from the repository root:

```sh
cargo build --manifest-path experiments/0002.000-verification/bridge/Cargo.toml
python3 experiments/0002.000-verification/bridge/extract.py examples/key_encoder/codec.lsr
cargo test --manifest-path experiments/0002.000-verification/bridge/Cargo.toml
```

[observed] The standalone crate declares its own workspace and uses only three
local Rust dependencies (`laser-core`, `laser-syntax`, `laser-sema`), with zero
external Rust crates. Python uses only its standard library. The extractor
writes one JSON object to stdout on success; unsupported extraction exits 2,
writes its diagnostic to stderr, and emits no JSON. Build the binary before
using the Python wrapper; the wrapper does not rebuild it implicitly.

[observed] The wrapper reads the source once, sends those exact UTF-8 bytes to
the binary's `SOURCE --stdin` entry point, and adds their SHA256 to `source`.
The Rust binary can also read `SOURCE` directly, but its output alone has no
cryptographic source hash. Source hashing does not establish translation
correctness or detect changes to the bridge itself; the experiment's artifact
binding must include the translator, path dependencies, and proof scripts.

The `laser-codec-integer-ir-v1` interface is:

- `source`: path, byte count, `sha256`, and `hash_bound_externally`.
- `encode`: source-derived tag, `tag_expr`, literal range bounds and their
  types, `shift`, `byte`, `emit`, validated operation order, selected byte span,
  and normalized parameter types.
- `decode`: source-derived selected tag, remaining-length check, `high`, signed
  accumulator `init`, literal range bounds, accumulator `step`, cursor changes,
  operation order, the validated outer cursor/tag/return envelope, selected
  byte span, and parameter types.
- `expression_nodes`: every translated expression's role, JSON-tree index
  path, parser node ID, byte span, and actual semantic type. Spans and IDs are
  source-local observations, not stable identities.
- `scope` and `trust`: explicit limits carried with every extracted term.

[observed] Expressions are arrays: `["int", n]`, `["var", name]`,
`["binary", op, lhs, rhs]`, `["cast", type, expr]`,
`["if", condition, then, else]`, `["index", input, index]`, and
`["len", input]`. Array indices in `expression_nodes.path` locate the actual
operand: binary 2/3, cast 2, conditional 1/2/3, index 1/2, and length 1.
Local bindings normalize to `n`, `i`, `shift`, `byte`, `high`, `input`, and
`offset`. Bound renaming does not change the kernels. Arithmetic reassociation
retains the new tree, rather than silently replacing it with a known formula.

[observed] The bridge checks exact runtime parameter, enum-payload, and return
types; explicit effects; allowed inert attributes; unique declarations; no
imports or extra items; the outer encoder iteration and enum match; and the
outer decoder initialization, while condition, tag read/advance, match, and
successful return. Match guards, shadowed selected bindings, labels, and
extra statements fail extraction. Every statement of the selected encoder and
decoder branches and loop bodies is accounted for in its original order.
Other enum/tag arm bodies are typechecked but neither translated nor claimed.

[observed] The supported numeric-expression fragment admits `+`, `-`, `*`,
`>>`, `&`, `^`, comparisons, checked `i64`/`u8` casts, expression conditionals
with exactly one expression in each branch, input indexing, and input length.
It accepts literal bounds and literals up to `u32::MAX`. Calls, arbitrary
methods, expression blocks, mutation inside expressions, early exits,
additional checks, and altered selected statement shapes are unsupported.
Unsupported syntax is rejected, never erased. Loop bounds and arithmetic
constants are extracted from source; changing them changes IR or is rejected.

[observed] Six focused tests passed. They check the original typed terms,
renaming of ten bound identifiers, the reassociation `(7-i)*8` to `56-i*8`,
a reversed byte-order shift, inserted effects/unmodeled control, and selected
signature/envelope changes. CLI fixtures independently show renaming preserves
normalized kernels, reassociation and reversed order change the shift AST, and
an effectful block inserted into the shift expression exits 2 with empty stdout.
This is translation testing, not a proof of correspondence or of codec laws.

[observed] Timings from [raw/bridge/measurements.json](../raw/bridge/measurements.json)
on this local machine: a cold standalone debug build, including all three path
dependencies, took **5.311 s**; warm build **0.0386 s**; a focused-test rerun
**0.280 s**. Five successful warm extractions including Python startup, parsing,
semantic analysis, serialization, and SHA256 binding had median **0.09175 s**
and maximum **0.11808 s**. The first recorded original extraction took
**0.18788 s**. Each measured child command has its actual launch PID, arguments,
exit status, elapsed duration, stdout, and stderr recorded under `raw/bridge/`.
No remote hosts or persistent services were used. The setup/authoring interval
was approximately **7 minutes of agent wall time**, concurrent with other pilot
lanes; the launch time was approximate, so this is not a precise labor measure.

[observed] Pilot's [numbers.rs](../../../crates/laser-pilot/src/numbers.rs) checks
each arithmetic result in the operand's primitive range, checks shift counts,
uses signed arithmetic right shift, and checks casts through `checked` in
[eval/expr.rs](../../../crates/laser-pilot/src/eval/expr.rs). Actual extracted
encoder shift arithmetic is `i53` before its `i64` cast; decoder high-byte XOR
is `u8`; accumulator arithmetic is `i64`; cursor/length expressions use `size`.
Their ranges are defined in [types.rs](../../../crates/laser-sema/src/types.rs).
The proof interpretation must check all intermediates and conditional evaluation
paths, rather than replacing checked arithmetic with unrestricted integers.

[inferred] Any G01–G04 result obtained from this IR is a numeric model claim
about the eight-byte integer payload and fixed selected tag/order, conditional
on valid buffer offsets and successful allocation. The bridge observes the
truncation check but does not prove buffer safety, prefix framing, allocation
behavior, arbitrary aliases, or whole-list/whole-decoder traversal (G05–G08).
The parser, semantic type tables, bridge validation/JSON, Python source binding,
primitive interpretation, and their relationship to actual Pilot execution
remain trusted. A checked theorem over these terms is not a theorem that this
Rust/Python translator corresponds to Laser or that a shipped artifact is
correct. Independent Pilot comparisons and negative controls can expose
specific mismatches; they cannot close that trust gap.


===== experiments/0002.000-verification/PROOFS.md =====
# Codec proof routes

[observed] `codec_proofs.py` consumes the bridge's typed JSON term and checks its
source SHA256 before constructing either arm. It does not prove that the bridge
translated that source correctly. The experiment is solver-trusted Z3 4.15.3,
installed as pinned package `z3-solver==4.15.3.0` in an isolated temporary venv
(installation wall time reported by the root runner: 5.602 seconds). No Lean,
kernel checking, proof certificate, remote solver, or production integration is
involved. Exact compressed SMT2 query inputs are retained beside each report;
they are reproducibility artifacts, not certificates.

[observed] Both arms reconstruct `encode.shift`, `encode.byte`, `encode.emit`,
`decode.high`, `decode.init`, and `decode.step` from the current IR. Both execute
all eight encoder iterations and all seven decoder reconstruction iterations.
The source cursor is normalized to the eight payload positions after checking
its fixed increments; the general buffer/cursor wrapper is outside the claims.
No proof is reused across a changed source hash. The same seed, timeout,
solver version, input domains, tag 2, and goal statements apply to paired arms.

[observed] The Int arm interprets arithmetic right shift as floor division by a
constant power of two; `x & 255` as nonnegative `x mod 256`; and byte `x ^ 128` as
`x+128` below 128 and `x-128` otherwise. Only these restricted bit operations are
accepted. Every xor lowering carries a separately proved byte-domain guard.
These primitive interpretations are trusted semantic correspondence, not a
proved theorem about the Rust evaluator. Explicit *proved* arithmetic lemmas
cover fixed-base decomposition, eight-digit reconstruction, the source decoder's
weighted value, the source encoder's biased value, and positional ordering.
Only successful lemmas can satisfy a downstream query dependency. Lemma
premises and SMT2 formulas are preserved in the query artifacts.

[observed] The BV arm uses 64-bit signed vectors for source integer values and
zero-extended byte values. For every source `+`, `-`, or `*`, it additionally
computes a signed 128-bit result and proves the actual source type's range
before narrowing. In particular, each decoder multiplication is checked before
its addition. Casts, shift counts, and bit-operation result ranges are checked.
The source type table determines bounds: i64 is the usual signed 64-bit range;
u8 is 0..255; i53 is **−(2^53−1)..(2^53−1)**, with shift width 54; size is
0..2^53−1, with shift width 53. Sources: `crates/laser-sema/src/types.rs`'s
`IntKind::range`, `crates/laser-pilot/src/numbers.rs`'s `checked`/`integer`, and
`crates/laser-pilot/src/eval/expr.rs`'s cast evaluation. Intermediate BV wrapping
cannot establish a goal without the separate successful overflow queries.

[observed] G01 checks each source byte against the big-endian digits of n+2^63,
including byte casts and all encoder checks. G02 checks every signed prefix for
all eight-byte payloads and every actual decoder intermediate. G03 checks the
complete source encode/decode composition and its checked-operation guards.
G04 checks signed less-than iff lexicographic source bytes, with exact tag 2.
Tag 2 is common to both keys, so including it does not change their ordering.
G03 depends on G01–G02; G04 depends on G01 and the route's ordering facts. These
are four related claims about one codec, not four independent consumers.

[observed] The held-out `reuse.synthetic-min` is a hand-modeled helper mechanics
test. Its only comparator premise is the call-level law `key(m)<key(n) iff m<n`,
instantiated only after this run's source-bound G04 succeeds. Its query contains
no codec implementation terms. It establishes no production reuse count or
product break-even point.

[observed] Initial development attempt 1 failed before solving any query due to
a Python `CheckSatResult` dictionary-key error; the report remains in
`raw/proofs-development-1.json`. Attempt 2 proved all goals, but used an
incorrectly narrow i53 model and replayed the body in the synthetic helper; its
metrics are not the final equivalent comparison. Attempt 3 corrected both,
added typed result checks for bit operations, and proved G01–G04 and the
synthetic helper in both arms. Its arithmetic wall time was 1.761356 s and BV
wall time 0.213293458 s; combined recheck wall was 1.975144208 s, process CPU
1.658525 s, peak RSS 62,799,872 bytes. The compressed exact query artifact was
14,493 bytes. These are initial development observations, not the randomized
maintenance-trial summary. The root runner records the baseline seeds,
maintenance variants, controls, and setup/repair costs separately.

[inferred] This is conditional evidence for the selected value kernel. It does
not establish source-bridge correctness, memory safety, buffer frames,
allocation behavior, malformed/truncated input handling, whole-decoder behavior,
compiler/backend correctness, lifecycle properties, or cheaper verification in
general. Unsupported terms, stale source bindings, counterexamples, unknowns,
and dependency failures remain explicit in reports. Per-query search defaults
to 5 seconds and is capped by the CLI at 30 seconds; no unknown is counted as a
proof. Human annotation/review effort and initial authoring CPU were not
reliably timed, so solver latency cannot be presented as total engineering-cost
savings.


===== experiments/0002.000-verification/LIFECYCLE.md =====
# G11/G12: a lifecycle protocol, finite exploration and induction

[observed] This experiment implements LLP 0002.000's separate stateful
workload ([§4.15](../../llp/0002.000-cheaper-formal-verification.research.md#p067),
G11/G12). It is an abstract protocol experiment. It does **not** prove the Rust
runtime or the Laser subscription implementation refines this model.

[observed] The baseline passes four complete finite reachable-state searches
and an inductive invariant check over mathematical, unbounded generation and
sequence integers. Four deliberate defects produce finite counterexamples and
symbolic counterexamples. No eventual completion, retirement, cancellation
latency, remote rollback, weak-memory, or arbitrary-concurrency claim follows.

## Frozen protocol and observations

[observed] [lifecycle.py](lifecycle.py) models one watch, one selected
registration/callback and one reusable host-operation slot. `State` records
generation, last accepted sequence, the operation's captured generation,
registration open/callback/detach/cancel flags, operation active/completed/
retired flags, buffer/token retention, host access, and token fencing. Initially
the registration is open at generation 0 and sequence -1; no operation is
active and no host state is retained. A slot can be reused only after retirement.
The selected registration cannot reopen after detach.

| Event | Enabled when | Effect |
|---|---|---|
| `advance_generation` | Registration open | Increase watch generation; abstracts another observation invalidating an older response |
| `submit` | Open, not cancelled, no active operation | Capture generation; retain buffer/token; allow host access |
| `cancel` | Not yet cancelled | Block this task's publications; fence its active token; callback capture remains until detach |
| `detach` | Not yet detached | Close registration, remove callback capture, cancel/fence; preserve host state |
| `host_complete` | Active, not completed | End host access; retain buffer/token |
| `retire` | Active and completed | Release buffer/token; mark retired |
| `update(g,q)` | `0 <= g <= current_generation`, `q >= 0` | Accept only current generation and increasing sequence; accepted input advances watch sequence; publish only to the open, uncancelled callback |

[observed] Publication is a Boolean observation **on the update edge**, not a
sticky last-result field. G11 checks that every observed publication has the
current generation and a strictly newer sequence than the pre-state. Accepted
updates advance the watch sequence even when no callback receives them, as in
`apply_update`. G12 checks that host access implies buffer and token retention
and no retirement. Additional targets check callback removal after detach and
buffer/token/fence retention for detached active operations. Host completion
and local retirement are deliberately distinct, allowing arbitrary delay
between them. No action is required to occur eventually.

## Finite result

[observed] Breadth-first search explores **all reachable states and enabled
edges** within each value domain, including rejected-update self-loops. It has
no trace-depth cutoff. Generation increments exceeding the bound are disabled;
input sequence values range from 0 through the declared maximum. These are
finite, bounded-value results without a cutoff theorem. They do not establish
the unbounded result by themselves.

| Maximum generation / input sequence | States | Edges | Maximum shortest reachability depth | Sample development-run seconds |
|---|---:|---:|---:|---:|
| 1 / 1 | 99 | 504 | 6 | 0.007866 |
| 2 / 2 | 264 | 2,340 | 7 | 0.036659 |
| 3 / 3 | 550 | 7,660 | 8 | 0.101092 |
| 4 / 4 | 990 | 20,100 | 9 | 0.232604 |

[observed] Controls search the 2/2 domain and stop on the first failure;
their state/edge counts are partial searches. The JSON preserves complete
shortest counterexample traces, including pre-state, input and post-state.

| Deliberate defect | First failing trace | States / edges before detection | Failed requirement |
|---|---|---:|---|
| Remove generation guard | advance generation; update generation 0 | 12 / 12 | G11 |
| Remove increasing-sequence guard | publish sequence 0; repeat sequence 0 | 24 / 37 | G11 |
| Permit retirement before completion | submit; retire | 19 / 22 | G12 host-access retention |
| Release buffer/token during detach | submit; detach | 17 / 20 | G12 retention and detached pending retention |

## Inductive result and its added work

[observed] Concrete exploration and symbolic verification invoke the same
transition function. The symbolic route uses `z3-solver==4.15.3.0` (Z3 4.15.3),
with deterministic solver seed 0 and a 5-second timeout per obligation. It uses
unbounded `Int`, not fixed-width machine integers. The query checks the initial
state and, for each event, searches for a state satisfying the invariant whose
enabled successor violates it. Publication is checked separately on the update
edge.

[observed] The three target invariant groups alone are not inductive: 25
queries yield 22 `unsat`, 3 `sat`, 0 `unknown`. The JSON retains these failures:
submission can start from a fictitious open-but-detached registration; detach
can start from an active operation with no buffer; retirement can start from a
completed operation whose host still has access. These are counterexamples to
the *candidate inductiveness*, not reachable failures of the baseline protocol.

[observed] Eight structural groups strengthen the invariant: counter domains,
registration shape, detached implies cancelled, active/retired complement,
host-access/completion relation, buffer lifetime, token lifetime, and active
cancellation fencing. The resulting eleven groups pass **89/89 `unsat`**
queries: 11 initial-state checks, 7 × 11 step checks, and one G11 edge check;
0 `sat`, 0 `unknown`. Thus, trusting this model, VC construction and Z3,
ordinary induction establishes the stated safety properties after any finite
number of allowed protocol events. This is an unbounded protocol safety result,
distinct from the finite searches above. No proof certificate was exported or
independently checked; this is solver-trusted, model-proved evidence.

[observed] Applying the same strengthened queries to the four controls yields
respectively 1, 1, 2 and 4 `sat` results, with 0 `unknown`. The finite control
traces establish that these seeded defects also have reachable witnesses.

[observed] Extra implementation beyond enumeration was 47 lines across symbolic
state construction, solver querying and induction, plus a 15-line concrete/SMT
logic adapter and eight strengthening groups. This excludes documentation and
the source/model correspondence review. The first recorded planning timestamp
was 2026-10-23 20:32:51 UTC; inspection of the first full result was at 20:35:50
UTC: an observed 179-second agent-work interval including model construction
and runs, excluding earlier orientation and later review/documentation. It is
not a human-hours estimate. Shared environment setup took 5.602 seconds as
reported by the coordinating session; it was not timed again in this script.

[observed] One recorded development run took 0.813685 seconds wall time and 0.770746
seconds process CPU. The target-only induction took 0.033307 seconds and the
strengthened baseline 0.052442 seconds. These are one warm local run, not a
performance distribution. [lifecycle-results.json](lifecycle-results.json)
contains the latest run's query, search, wall and CPU timings; rerunning changes
those measurements, while the sample above remains a historical observation.

## Correspondence and remaining assumptions

[observed] Source hashes in the JSON pin the inspected versions, including
existing uncommitted work in the shared tree. The table is a reviewable mapping
and test evidence, **not a proved simulation relation**.

| Model item | Actual source / existing fixture | Difference or unverified premise |
|---|---|---|
| Generation capture/advance | [client.lsr](../../examples/subscription/client.lsr): `observe`, generation captured before `http.get` | Model permits arbitrary repeated advances; it does not represent all other registrations |
| G11 update guard and sequence advancement | `apply_update`, `deliver`; [subscription tests](../../examples/subscription/tests.lsr): “older generation cannot replace a newer response” | Actual counters are checked `i53`; model uses unbounded integers, with no wrap or overflow semantics |
| Open callback check | `Registration.close`, `detach`, `deliver`; “listener A closes B during delivery” | One Boolean stands for one capture; no heap-graph proof or callback-body/reentrancy semantics |
| Cancellation and fencing | [outcomes.rs](../../crates/laser-pilot/src/outcomes.rs): `cancel_wait`; [world.rs](../../crates/laser-pilot/src/world.rs): `detach_fetch`; `cancellation_detaches_without_waiting_for_host_completion` | Actual cancellation immediately detaches the pending fetch; registration cleanup can occur later. Model separates task cancel from registration detach. Its cancel guard abstracts this task's inability to publish; it is not a rule for arbitrary direct callers of `apply_update` |
| Buffer/token ownership | `submit_fetch`, `detach_fetch`, `census`; [lifecycle_tests.rs](../../crates/laser-pilot/src/eval/lifecycle_tests.rs): `cancelled_fetch_pending_roots_are_only_buffer_and_fenced_token` | Retention flags abstract actual heap ownership; allocation failure, payload integrity, roots and aliases are not proved |
| Host completion and retirement | `World::complete`; `parked_task_cancellation_releases_app_before_pending_io_retires` | Actual `complete` combines host completion, delivery decision and release. The model splits completion and retirement; no formal stuttering/refinement proof connects the split |
| Late completion cannot invoke callback | `World::complete` tests `detached`, world validity, scope/task openness and task cancellation | Model combines these mechanisms with the subscription guard; real delivery wakes a task and does not itself call the listener |

[observed] Existing correspondence checks run on this tree:

```text
cargo test -p laser-pilot runner::lifecycle_tests
12 passed; 0 failed; 0.02s test execution

cargo run -q -p laser-cli -- test examples/subscription
15 passed; 0 failed; 0 errors; 51ms reported by Laser
```

[observed] An initial filter `eval::lifecycle_tests` selected zero tests;
the corrected `runner::lifecycle_tests` command above ran all twelve. These
tests support the reviewed examples but do not close the source/model bridge.

[inferred] To transfer the theorem to the runtime would additionally require:
an abstraction relation for registration, task and operation ownership; a proof
that every implementation step preserves it; validation of actual checked
counter behavior; and a host contract that a completion identifies the right
operation and ends **all** host access before retirement releases storage.
The current model assumes atomic event steps, one active matched operation,
no completion delivered to a reused slot under an old identity, and no host
access after `host_complete`. Those host-access/completion assumptions remain
unverified. It does not model real network I/O, multiple operations, multiple
listener interleavings, session reset/fault recovery, write commitment, or
unknown-outcome obligations. `operation_generation` records a submission but
does not constrain the independent update input to originate from that slot.

## Reproduce

[observed] No CI check, runtime dependency or production edit was added.
Finite exploration requires only Python's standard library:

```sh
python3 experiments/0002.000-verification/lifecycle.py --finite-only --output /tmp/laser-lifecycle-finite.json
```

The complete recorded command used the shared temporary pinned environment:

```sh
/var/folders/yp/_12yp6653wn7x0_vvt87c5q80000gn/T/laser-verification-20261023-i6td36jw/venv/bin/python experiments/0002.000-verification/lifecycle.py
```

Its default result path is
`experiments/0002.000-verification/lifecycle-results.json`. With a different
Python environment, install exactly `z3-solver==4.15.3.0` outside the repository
and use that Python for the same command. Exit status 0 means baseline searches
and induction passed and all expected negative controls were detected; it does
not mean the negative controls passed safety.


===== examples/key_encoder/codec.lsr =====
#[profile(systems)]

#[id("003383b8d878")]
#[derive(Eq, Ord, Clone)]
pub enum Value {
  Null,
  Bool(bool),
  Int(i64),
  String(string),
}

#[id("dd0ca033c66b")]
pub fn encode(values: []Value, inout out: List<u8>) ! {alloc, trap} {
  for value in values {
    match value {
      Value.Null => out.push(0),
      Value.Bool(b) => {
        out.push(1)
        out.push(if b {
          1
        } else {
          0
        })
      },
      Value.Int(n) => {
        out.push(2)
        for i in 0..8 {
          let shift = ((7 - i) * 8) as i64
          let byte = n >> shift & 255
          out.push(if i == 0 {
            byte ^ 128
          } else {
            byte
          } as u8)
        }
      },
      Value.String(s) => {
        out.push(3)
        for byte in s.bytes().to_list() {
          out.push(byte)
          if byte == 0 {
            out.push(255)
          }
        }
        out.push(0)
        out.push(0)
      },
    }
  }
}

#[id("19e9d412f775")]
pub fn decode(input: []u8) -> Option<List<Value>> ! {alloc, trap} {
  let mut values: List<Value> = List.empty()
  let mut offset: size = 0
  while offset < input.len() {
    let tag = input[offset]
    offset += 1
    match tag {
      0 => values.push(Value.Null),
      1 => {
        if offset == input.len() || input[offset] > 1 {
          return None
        }
        values.push(Value.Bool(input[offset] == 1))
        offset += 1
      },
      2 => {
        if input.len() - offset < 8 {
          return None
        }
        let high = (input[offset] ^ 128) as i64
        let mut n: i64 = if high >= 128 {
          high - 256
        } else {
          high
        }
        offset += 1
        for i in 0..7 {
          n = n * 256 + input[offset] as i64
          offset += 1
        }
        values.push(Value.Int(n))
      },
      3 => {
        let mut raw: List<u8> = List.empty()
        let mut ended = false
        while offset < input.len() {
          let byte = input[offset]
          offset += 1
          if byte != 0 {
            raw.push(byte)
            continue
          }
          if offset == input.len() {
            return None
          }
          let escape = input[offset]
          offset += 1
          if escape == 0 {
            ended = true
            break
          }
          if escape != 255 {
            return None
          }
          raw.push(0)
        }
        if !ended {
          return None
        }
        let text = match string.from_utf8(bytes.from_list(raw)) {
          Ok(s) => s,
          Err(_) => return None,
        }
        values.push(Value.String(text))
      },
      _ => return None,
    }
  }
  Some(values)
}


===== crates/laser-pilot/src/numbers.rs =====
use crate::{
    fault::{RuntimeResult, Trap},
    value::Value,
};
use laser_sema::types::IntKind;
use laser_syntax::ast::BinOp;

pub fn checked(kind: IntKind, value: i128) -> RuntimeResult<Value> {
    let (lo, hi) = kind.range();
    if (lo..=hi).contains(&value) {
        Ok(Value::Int { kind, value })
    } else {
        Err(overflow(kind))
    }
}

fn overflow(kind: IntKind) -> Trap {
    Trap::new(
        "E_OVERFLOW",
        format!("result outside {} range", kind.name()),
    )
}

// @ref LLP 0001.002#6-numeric-semantics — checks are identical in every build mode
pub fn integer(op: BinOp, kind: IntKind, a: i128, b: i128) -> RuntimeResult<Value> {
    let raw = match op {
        BinOp::Add => a.checked_add(b),
        BinOp::Sub => a.checked_sub(b),
        BinOp::Mul => a.checked_mul(b),
        BinOp::Div | BinOp::Rem if b == 0 => {
            return Err(Trap::new(
                "E_DIVIDE_BY_ZERO",
                "division or remainder by zero",
            ));
        }
        BinOp::Div => a.checked_div(b),
        BinOp::Rem => a.checked_rem(b),
        BinOp::BitAnd => Some(a & b),
        BinOp::BitOr => Some(a | b),
        BinOp::BitXor => Some(a ^ b),
        BinOp::Shl | BinOp::Shr => {
            let bits = match kind {
                IntKind::I8 | IntKind::U8 => 8,
                IntKind::I16 | IntKind::U16 => 16,
                IntKind::I32 | IntKind::U32 => 32,
                IntKind::I64 | IntKind::U64 => 64,
                IntKind::I53 => 54,
                IntKind::Size => 53,
            };
            if b < 0 || b >= bits {
                return Err(overflow(kind));
            }
            if op == BinOp::Shl {
                a.checked_mul(1i128 << b)
            } else {
                Some(a >> b)
            }
        }
        _ => return Err(Trap::type_error("integer arithmetic operator")),
    };
    checked(kind, raw.ok_or_else(|| overflow(kind))?)
}

pub fn intrinsic(name: &str, args: &[Value]) -> RuntimeResult<Value> {
    let Some(Value::Int { kind, value: a }) = args.first() else {
        return Err(Trap::type_error("integer receiver"));
    };
    let (kind, a) = (*kind, *a);
    if name == "try_from" {
        let value = match args.get(1).unwrap_or(&args[0]) {
            Value::Float(n) if n.is_finite() => {
                // All supported integer ranges fit strictly inside i128, so this
                // conversion cannot saturate into an otherwise valid destination.
                n.trunc() as i128
            }
            Value::Float(_) => return Ok(Value::none()),
            value => value.as_int()?,
        };
        return Ok(checked(kind, value)
            .map(Value::some)
            .unwrap_or_else(|_| Value::none()));
    }
    // @ref LLP 0001.002#6-numeric-semantics — bit counts use the value's 64-bit two's-complement form, including i53
    if matches!(name, "popcount" | "ctz" | "clz") {
        let bits = a as u64;
        let value = match name {
            "popcount" => bits.count_ones(),
            "ctz" => bits.trailing_zeros(),
            _ => bits.leading_zeros(),
        };
        return Ok(Value::Int {
            kind: IntKind::U32,
            value: value as i128,
        });
    }
    let b = args.get(1).map(Value::as_int).transpose()?.unwrap_or(0);
    let (lo, hi) = kind.range();
    let op = name.rsplit('_').next().unwrap_or(name);
    let arithmetic = match op {
        "add" => a.checked_add(b),
        "sub" => a.checked_sub(b),
        "mul" => a.checked_mul(b),
        "div" => a.checked_div(b),
        _ => None,
    };
    if name.starts_with("checked_") {
        return Ok(arithmetic
            .and_then(|v| checked(kind, v).ok())
            .map(Value::some)
            .unwrap_or_else(Value::none));
    }
    if name.starts_with("saturating_") {
        return checked(
            kind,
            arithmetic
                .unwrap_or(if a.is_negative() ^ b.is_negative() {
                    i128::MIN
                } else {
                    i128::MAX
                })
                .clamp(lo, hi),
        );
    }
    if name.starts_with("wrapping_") {
        // i53's symmetric range has 2^54-1 members; wrap modulo that range.
        let width = hi - lo + 1;
        let value = match op {
            "add" => ((a - lo).rem_euclid(width) + b.rem_euclid(width)).rem_euclid(width) + lo,
            "sub" => ((a - lo).rem_euclid(width) - b.rem_euclid(width)).rem_euclid(width) + lo,
            "mul" => {
                let x = a.rem_euclid(width) as u128;
                let y = b.rem_euclid(width) as u128;
                (((x * y) % width as u128) as i128 - lo).rem_euclid(width) + lo
            }
            _ => return Err(Trap::unsupported(name)),
        };
        return checked(kind, value);
    }
    match name {
        "abs" => checked(kind, a.abs()),
        "min" => checked(kind, a.min(b)),
        "max" => checked(kind, a.max(b)),
        "to_string" => Ok(Value::string(a.to_string())),
        "div_floor" | "rem_euclid" if b == 0 => {
            Err(Trap::new("E_DIVIDE_BY_ZERO", "division by zero"))
        }
        "div_floor" => checked(kind, a / b - i128::from(a % b != 0 && (a < 0) != (b < 0))),
        "rem_euclid" => checked(kind, a.rem_euclid(b)),
        _ => Err(Trap::unsupported(format!("integer intrinsic {name}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_integer_bound_is_checked() {
        for kind in [
            IntKind::I8,
            IntKind::I16,
            IntKind::I32,
            IntKind::I64,
            IntKind::U8,
            IntKind::U16,
            IntKind::U32,
            IntKind::U64,
            IntKind::I53,
            IntKind::Size,
        ] {
            let (lo, hi) = kind.range();
            assert!(checked(kind, lo).is_ok());
            assert!(checked(kind, hi).is_ok());
            assert_eq!(
                integer(BinOp::Add, kind, hi, 1).unwrap_err().code,
                "E_OVERFLOW"
            );
            assert_eq!(
                integer(BinOp::Sub, kind, lo, 1).unwrap_err().code,
                "E_OVERFLOW"
            );
            assert_eq!(
                integer(BinOp::Div, kind, 1, 0).unwrap_err().code,
                "E_DIVIDE_BY_ZERO"
            );
            assert_eq!(
                integer(BinOp::Rem, kind, 1, 0).unwrap_err().code,
                "E_DIVIDE_BY_ZERO"
            );
            assert_eq!(
                integer(BinOp::Shl, kind, 1, -1).unwrap_err().code,
                "E_OVERFLOW"
            );
        }
        assert_eq!(IntKind::I53.range(), (-9007199254740991, 9007199254740991));
        assert_eq!(
            intrinsic(
                "wrapping_add",
                &[
                    Value::Int {
                        kind: IntKind::U8,
                        value: 255
                    },
                    Value::int(1)
                ]
            )
            .unwrap()
            .as_int()
            .unwrap(),
            0
        );
    }
}

===== experiments/0002.000-verification/bridge/src/tests.rs =====
use super::*;

const SOURCE: &str = include_str!("../../../../examples/key_encoder/codec.lsr");

fn ir(source: &str) -> Json {
    extract("fixture.lsr", source).unwrap()
}
fn kernel(ir: &Json, name: &str) -> Json {
    let mut kernel = ir.get(name).unwrap().clone();
    if let Json::Object(entries) = &mut kernel {
        entries.retain(|(key, _)| key != "selected_span");
    }
    kernel
}
fn rename_identifier(source: &str, from: &str, to: &str) -> String {
    let mut output = String::new();
    let mut word = String::new();
    for ch in source.chars().chain(std::iter::once('\0')) {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            word.push(ch);
        } else {
            output.push_str(if word == from { to } else { &word });
            word.clear();
            if ch != '\0' {
                output.push(ch);
            }
        }
    }
    output
}

#[test]
fn original_exports_source_terms_and_real_primitive_types() {
    let output = ir(SOURCE);
    let encoder = output.get("encode").unwrap();
    let decoder = output.get("decode").unwrap();
    assert_eq!(encoder.get("tag").unwrap().as_i64(), Some(2));
    assert_eq!(
        encoder.get("loop").unwrap().get("end").unwrap().as_i64(),
        Some(8)
    );
    assert_eq!(
        decoder.get("loop").unwrap().get("end").unwrap().as_i64(),
        Some(7)
    );
    let nodes = output.get("expression_nodes").unwrap().as_array().unwrap();
    for (role, path, expected_type) in [
        ("encode.shift", vec![], "i64"),
        ("encode.shift", vec![2], "i53"),
        ("decode.high", vec![2], "u8"),
        ("decode.step", vec![], "i64"),
    ] {
        let path = Json::Array(path.into_iter().map(|i: u32| i.into()).collect());
        let entry = nodes
            .iter()
            .find(|node| {
                node.get("role").and_then(Json::as_str) == Some(role)
                    && node.get("path") == Some(&path)
            })
            .unwrap();
        assert_eq!(entry.get("type").unwrap().as_str(), Some(expected_type));
    }
}

#[test]
fn binding_renames_preserve_normalized_kernels() {
    let original = ir(SOURCE);
    let mut renamed = SOURCE.to_string();
    for (from, to) in [
        ("i", "position"),
        ("n", "number"),
        ("shift", "bit_count"),
        ("byte", "octet"),
        ("high", "first"),
        ("offset", "cursor"),
        ("input", "encoded"),
        ("out", "destination"),
        ("values", "items"),
        ("value", "item"),
    ] {
        renamed = rename_identifier(&renamed, from, to);
    }
    let renamed = ir(&renamed);
    assert_eq!(kernel(&original, "encode"), kernel(&renamed, "encode"));
    assert_eq!(kernel(&original, "decode"), kernel(&renamed, "decode"));
}

#[test]
fn arithmetic_reassociation_is_extracted_without_replacing_the_formula() {
    let original = ir(SOURCE);
    let edited = ir(&SOURCE.replace("((7 - i) * 8)", "(56 - i * 8)"));
    let new_shift = edited.get("encode").unwrap().get("shift").unwrap();
    assert_ne!(
        original.get("encode").unwrap().get("shift"),
        Some(new_shift)
    );
    assert_eq!(
        new_shift,
        &array(vec![
            string("cast"),
            string("i64"),
            array(vec![
                string("binary"),
                string("-"),
                array(vec![string("int"), 56u32.into()]),
                array(vec![
                    string("binary"),
                    string("*"),
                    array(vec![string("var"), string("i")]),
                    array(vec![string("int"), 8u32.into()])
                ])
            ])
        ])
    );
}

#[test]
fn wrong_byte_order_changes_the_exported_term() {
    let original = ir(SOURCE);
    let edited = ir(&SOURCE.replace("((7 - i) * 8)", "(i * 8)"));
    assert_ne!(
        original.get("encode").unwrap().get("shift"),
        edited.get("encode").unwrap().get("shift")
    );
}

#[test]
fn inserted_effects_and_unmodeled_control_are_rejected() {
    for edited in [
        SOURCE.replace("out.push(2)", "out.push(2)\n        out.push(9)"),
        SOURCE.replace(
            "let shift = ((7 - i) * 8) as i64",
            "let shift = {\n            out.push(9)\n            ((7 - i) * 8) as i64\n          }",
        ),
        SOURCE.replace(
            "n = n * 256 + input[offset] as i64",
            "values.push(Value.Null)\n          n = n * 256 + input[offset] as i64",
        ),
        SOURCE.replace("byte ^ 128", "out.push(9)\n            byte ^ 128"),
        SOURCE.replace(
            "for i in 0..8 {",
            "for i in 0..8 {\n          if i == 3 { break }",
        ),
    ] {
        assert!(extract("effect.lsr", &edited).is_err());
    }
}

#[test]
fn selected_envelope_and_runtime_type_changes_are_rejected() {
    for edited in [
        SOURCE.replace("inout out: List<u8>", "own out: List<u8>"),
        SOURCE.replace("Int(i64)", "Int(u64)"),
        SOURCE.replace("offset += 1\n    match tag", "offset += 2\n    match tag"),
        SOURCE.replace("match value {", "out.push(9)\n    match value {"),
        format!("{SOURCE}\nfn extra() ! {{}} {{}}\n"),
    ] {
        assert!(extract("envelope.lsr", &edited).is_err());
    }
}

===== crates/laser-sema/src/types.rs =====
//! The resolved type representation shared by sema and Pilot.
//! @ref LLP 0001.002#4-types — the type vocabulary

use crate::tables::DefId;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IntKind {
    I8,
    I16,
    I32,
    I64,
    U8,
    U16,
    U32,
    U64,
    /// `[-(2^53-1), 2^53-1]`; the default type of an unconstrained literal.
    I53,
    /// `[0, 2^53-1]`; lengths, indices, capacities.
    Size,
}

impl IntKind {
    pub fn name(self) -> &'static str {
        match self {
            IntKind::I8 => "i8",
            IntKind::I16 => "i16",
            IntKind::I32 => "i32",
            IntKind::I64 => "i64",
            IntKind::U8 => "u8",
            IntKind::U16 => "u16",
            IntKind::U32 => "u32",
            IntKind::U64 => "u64",
            IntKind::I53 => "i53",
            IntKind::Size => "size",
        }
    }

    pub fn from_name(s: &str) -> Option<IntKind> {
        Some(match s {
            "i8" => IntKind::I8,
            "i16" => IntKind::I16,
            "i32" => IntKind::I32,
            "i64" => IntKind::I64,
            "u8" => IntKind::U8,
            "u16" => IntKind::U16,
            "u32" => IntKind::U32,
            "u64" => IntKind::U64,
            "i53" => IntKind::I53,
            "size" => IntKind::Size,
            _ => return None,
        })
    }

    /// Inclusive range, exact on every target.
    pub fn range(self) -> (i128, i128) {
        match self {
            IntKind::I8 => (i8::MIN as i128, i8::MAX as i128),
            IntKind::I16 => (i16::MIN as i128, i16::MAX as i128),
            IntKind::I32 => (i32::MIN as i128, i32::MAX as i128),
            IntKind::I64 => (i64::MIN as i128, i64::MAX as i128),
            IntKind::U8 => (0, u8::MAX as i128),
            IntKind::U16 => (0, u16::MAX as i128),
            IntKind::U32 => (0, u32::MAX as i128),
            IntKind::U64 => (0, u64::MAX as i128),
            IntKind::I53 => (-((1i128 << 53) - 1), (1i128 << 53) - 1),
            IntKind::Size => (0, (1i128 << 53) - 1),
        }
    }

    pub fn is_signed(self) -> bool {
        matches!(
            self,
            IntKind::I8 | IntKind::I16 | IntKind::I32 | IntKind::I64 | IntKind::I53
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FloatKind {
    F32,
    F64,
}

/// Effects, as a small set. @ref LLP 0001.002#9-effects-and-capabilities
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Effect {
    Alloc,
    Io,
    Async,
    Block,
    Nondet,
    Trap,
}

impl Effect {
    pub const ALL: [Effect; 6] = [
        Effect::Alloc,
        Effect::Io,
        Effect::Async,
        Effect::Block,
        Effect::Nondet,
        Effect::Trap,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Effect::Alloc => "alloc",
            Effect::Io => "io",
            Effect::Async => "async",
            Effect::Block => "block",
            Effect::Nondet => "nondet",
            Effect::Trap => "trap",
        }
    }

    pub fn from_name(s: &str) -> Option<Effect> {
        Effect::ALL.into_iter().find(|e| e.name() == s)
    }
}

/// A set of effects plus the generic effect variables (`+ E`) it carries.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct EffectSet {
    pub effects: Vec<Effect>,
    pub vars: Vec<DefId>,
}

impl EffectSet {
    pub fn empty() -> EffectSet {
        EffectSet::default()
    }

    pub fn contains(&self, e: Effect) -> bool {
        self.effects.contains(&e)
    }

    pub fn insert(&mut self, e: Effect) {
        if !self.effects.contains(&e) {
            self.effects.push(e);
            self.effects.sort();
        }
    }

    pub fn union(&self, other: &EffectSet) -> EffectSet {
        let mut out = self.clone();
        for e in &other.effects {
            out.insert(*e);
        }
        for v in &other.vars {
            if !out.vars.contains(v) {
                out.vars.push(*v);
            }
        }
        out
    }

    /// Effects in `self` that `other` does not declare; the basis of
    /// `E_EFFECT_NOT_DECLARED`.
    pub fn minus(&self, other: &EffectSet) -> Vec<Effect> {
        self.effects
            .iter()
            .copied()
            .filter(|e| !other.contains(*e))
            .collect()
    }
}

/// A resolved type. Nominal types point at their declaration; builtin
/// library types (`List`, `Map`, `Option`, …) are declarations too, created
/// by sema's builtin table, so Pilot recognizes them through `DefInfo`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Ty {
    Bool,
    Int(IntKind),
    Float(FloatKind),
    Str,
    Bytes,
    Unit,
    Never,
    Tuple(Vec<Ty>),
    Array(u64, Box<Ty>),
    /// `[]T` or `[]mut T`; second-class.
    View {
        mutable: bool,
        elem: Box<Ty>,
    },
    Fn {
        is_async: bool,
        params: Vec<Ty>,
        // LANE-STUB(i3-cli): preserve/render these two fields in query.rs,
        // session_types.rs and session_compile.rs when integrating the shared type.
        param_modes: Vec<laser_syntax::ast::ParamMode>,
        ret: Box<Ty>,
        effects: EffectSet,
        /// None is unbounded; Some([]) explicitly excludes captured authority.
        uses: Option<Vec<String>>,
    },
    /// A record, enum, resource, newtype, refinement, or builtin, with its
    /// generic arguments in declaration order.
    Adt {
        def: DefId,
        args: Vec<Ty>,
    },
    /// A generic parameter in scope.
    Param(DefId),
    /// `T @r`, with the region's binding.
    Region {
        inner: Box<Ty>,
        region: DefId,
    },
    /// `Self` inside a trait; replaced by the implementing type at impls.
    SelfTy,
    /// An inference variable; never escapes sema.
    Infer(u32),
    /// The type of an expression that failed to check; suppresses cascades.
    Error,
}

impl Ty {
    pub fn unit() -> Ty {
        Ty::Unit
    }

    pub fn is_error(&self) -> bool {
        matches!(self, Ty::Error)
    }

    pub fn adt(def: DefId, args: Vec<Ty>) -> Ty {
        Ty::Adt { def, args }
    }
}
