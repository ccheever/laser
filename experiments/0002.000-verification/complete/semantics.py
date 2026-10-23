"""Outcome-complete, source-IR interpreter for the selected integer branches.

This is isolated research tooling. It does not prove its correspondence to Pilot.
Numeric BV128 values represent Pilot's signed i128 storage, including unchecked
usize-to-size length results. Every source arithmetic result is checked before
use; widened BV256 avoids mistaking wrapped arithmetic for a valid result.
"""
from __future__ import annotations

import copy
import hashlib
import json
from dataclasses import dataclass, field
from pathlib import Path

import z3

WIDTH = 128
SIZE_MAX = (1 << 53) - 1
USIZE_MAX = (1 << 64) - 1
MIN_I64, MAX_I64 = -(1 << 63), (1 << 63) - 1
RANGES = {"i64": (MIN_I64, MAX_I64), "i53": (-SIZE_MAX, SIZE_MAX),
          "size": (0, SIZE_MAX), "u8": (0, 255)}
BITS = {"i64": 64, "i53": 54, "size": 53, "u8": 8}


def canonical_hash(value):
    return hashlib.sha256(json.dumps(value, sort_keys=True, separators=(",", ":")).encode()).hexdigest()


def load_ir(path):
    ir = json.loads(Path(path).read_text())
    if ir.get("schema") != "laser-codec-integer-complete-ir-v1":
        raise ValueError("unsupported complete branch IR schema")
    source = Path(ir["source"]["path"])
    if hashlib.sha256(source.read_bytes()).hexdigest() != ir["source"]["sha256"]:
        raise ValueError("source/IR hash mismatch")
    recorded = ir.get("ir_sha256")
    unsigned = {k: v for k, v in ir.items() if k != "ir_sha256"}
    if recorded != canonical_hash(unsigned):
        raise ValueError("complete IR hash mismatch")
    expected_ranges = {kind: {"minimum": str(low), "maximum": str(high)} for kind, (low, high) in RANGES.items()}
    if ir.get("integer_ranges") != expected_ranges:
        raise ValueError("source integer primitive ranges differ from frozen complete model")
    if ir["decode"]["entry"]["selected_tag"] != 2 or ir["encode"]["entry"]["selected_variant"] != "Value.Int":
        raise ValueError("complete theorem requires the selected integer branch/tag2")
    return ir


def conjunction(items):
    return z3.simplify(z3.And(*items))


def disjunction(items):
    return z3.simplify(z3.Or(*items))


def live(path):
    return not z3.is_false(z3.simplify(path)) if isinstance(path, z3.AstRef) else bool(path)


@dataclass
class Buffer:
    name: str
    contents: object
    length: object
    kind: str


@dataclass
class State:
    env: dict
    path: object = True
    status: str = "Continue"
    trap: str | None = None
    span: object = None
    reads: list = field(default_factory=list)
    pushes: list = field(default_factory=list)
    steps: list = field(default_factory=list)

    def fork(self):
        return State(dict(self.env), self.path, self.status, self.trap, self.span,
                     list(self.reads), list(self.pushes), list(self.steps))


class Machine:
    def __init__(self, symbolic=True):
        self.symbolic = symbolic
        self.terminals = []
        self.checks = []
        self.allocations = []
        self.resource_outcomes = []
        if symbolic:
            # The complete prior Value prefix includes every enum variant.
            value = z3.Datatype("CompleteCodecValue")
            value.declare("VNull")
            value.declare("VBool", ("bool_value", z3.BoolSort()))
            value.declare("VInt", ("int_value", z3.BitVecSort(64)))
            value.declare("VString", ("string_value", z3.StringSort()))
            self.value_sort = value.create()

    def num(self, value):
        return z3.BitVecVal(value, WIDTH) if self.symbolic else int(value)

    def truth(self, value):
        return z3.BoolVal(value) if self.symbolic else bool(value)

    def both(self, *values):
        return conjunction(values) if self.symbolic else all(values)

    def negate(self, value):
        return z3.Not(value) if self.symbolic else not value

    def bounded(self, value, low, high):
        return self.both(value >= self.num(low), value <= self.num(high))

    def constrain(self, state, predicate):
        branch = state.fork()
        branch.path = self.both(branch.path, predicate)
        return branch

    def check(self, state, predicate, code, label, span):
        before = state.path
        self.checks.append({"path": before, "condition": predicate, "kind": label,
                            "code": code, "span": span})
        failed = self.constrain(state, self.negate(predicate))
        if live(failed.path):
            failed.status, failed.trap, failed.span = "Trap", code, span
            self.terminals.append(failed)
        state.path = self.both(before, predicate)

    def checked(self, state, raw, type_, label, span):
        low, high = RANGES[type_]
        if self.symbolic and raw.size() == 256:
            good = self.both(raw >= z3.BitVecVal(low, 256), raw <= z3.BitVecVal(high, 256))
            self.check(state, good, "E_OVERFLOW", label + ":" + type_, span)
            return z3.simplify(z3.Extract(127, 0, raw))
        self.check(state, self.bounded(raw, low, high), "E_OVERFLOW", label + ":" + type_, span)
        return z3.simplify(raw) if self.symbolic else raw

    def binary(self, state, op, left, right, type_, span):
        if op in ("==", "!=", "<", "<=", ">", ">="):
            return {"==": lambda: left == right, "!=": lambda: left != right,
                    "<": lambda: left < right, "<=": lambda: left <= right,
                    ">": lambda: left > right, ">=": lambda: left >= right}[op]()
        if op in ("&&", "||"):
            return self.both(left, right) if op == "&&" else self.negate(self.both(self.negate(left), self.negate(right)))
        if op in ("+", "-", "*"):
            a = z3.SignExt(128, left) if self.symbolic else left
            b = z3.SignExt(128, right) if self.symbolic else right
            raw = {"+": lambda: a + b, "-": lambda: a - b, "*": lambda: a * b}[op]()
            return self.checked(state, raw, type_, op, span)
        if op in (">>", "<<"):
            self.check(state, self.bounded(right, 0, BITS[type_] - 1), "E_OVERFLOW", "shift-count:" + type_, span)
            if self.symbolic:
                raw = left >> right if op == ">>" else z3.SignExt(128, left) << z3.ZeroExt(128, right)
            else:
                raw = (left >> right if op == ">>" else left << right) if 0 <= right < BITS[type_] else 0
            return self.checked(state, raw, type_, op, span)
        if op in ("&", "|", "^"):
            raw = {"&": lambda: left & right, "|": lambda: left | right, "^": lambda: left ^ right}[op]()
            return self.checked(state, raw, type_, op, span)
        raise ValueError("unsupported binary operator " + op)

    def allocation(self, state, primitive, span):
        # Resource failure is fatal Rust host failure, never a catchable Laser trap.
        self.allocations.append({"path": state.path, "primitive": primitive, "span": span,
                                 "completed_pushes": len(state.pushes)})

    def host_abort_point(self, state, transition, span):
        if self.symbolic and live(state.path):
            snapshot = state.fork()
            snapshot.status, snapshot.trap, snapshot.span = "HostAbort", "fatal host resource failure", span
            self.resource_outcomes.append({"transition": transition, "state": snapshot})

    def expr(self, node, state):
        if not live(state.path):
            return []
        kind, span, type_ = node["kind"], node.get("span"), node["type"]
        self.host_abort_point(state, "evaluate " + kind, span)
        if kind == "int":
            return [(state, self.checked(state, self.num(int(node["value"])), type_, "literal", span))]
        if kind == "bool":
            return [(state, self.truth(node["value"]))]
        if kind == "var":
            return [(state, state.env[node["binding"]])]
        if kind == "empty_list":
            self.allocation(state, "list.empty", span)
            contents = z3.K(z3.BitVecSort(WIDTH), self.value_sort.VNull) if self.symbolic else []
            return [(state, Buffer("values", contents, self.num(0), "Value"))]
        if kind in ("cast", "unary", "value_int", "len"):
            child = node["buffer"] if kind == "len" else node["value"]
            answer = []
            for branch, value in self.expr(child, state):
                if kind == "len":
                    result = value.length  # Value::size does not check its range.
                elif kind == "cast":
                    result = self.checked(branch, value, node["to"], "cast", span)
                elif kind == "value_int":
                    result = self.value_sort.VInt(z3.Extract(63, 0, value)) if self.symbolic else {"Int": value}
                    self.allocation(branch, "Value.Int constructor payload", span)
                elif node["op"] == "-":
                    wide = -z3.SignExt(128, value) if self.symbolic else -value
                    result = self.checked(branch, wide, type_, "negate", span)
                elif node["op"] == "!":
                    if type_ == "bool":
                        result = self.negate(value)
                    else:
                        raw = ~value
                        if type_ in ("u8", "size"):
                            raw = raw & self.num(RANGES[type_][1])
                        result = self.checked(branch, raw, type_, "not", span)
                else:
                    raise ValueError("unsupported unary operator")
                answer.append((branch, result))
            return answer
        if kind == "binary":
            answer = []
            for branch, left in self.expr(node["left"], state):
                if node["op"] in ("&&", "||"):
                    take = left if node["op"] == "&&" else self.negate(left)
                    skip = self.constrain(branch, self.negate(take))
                    if live(skip.path):
                        answer.append((skip, self.truth(node["op"] == "||")))
                    branch = self.constrain(branch, take)
                for done, right in self.expr(node["right"], branch):
                    answer.append((done, self.binary(done, node["op"], left, right, type_, span)))
            return answer
        if kind == "if":
            answer = []
            for branch, condition in self.expr(node["condition"], state):
                answer.extend(self.expr(node["then"], self.constrain(branch, condition)))
                answer.extend(self.expr(node["else"], self.constrain(branch, self.negate(condition))))
            return answer
        if kind == "index":
            answer = []
            for branch, buffer in self.expr(node["buffer"], state):
                for done, index in self.expr(node["index"], branch):
                    good = self.both(index >= self.num(0), index <= self.num(USIZE_MAX), index < buffer.length)
                    self.check(done, good, "E_INDEX_OUT_OF_RANGE", "input-bounds", span)
                    if not live(done.path):
                        continue
                    value = z3.ZeroExt(120, z3.Select(buffer.contents, index)) if self.symbolic else buffer.contents[index]
                    done.reads.append({"index": index, "value": value, "span": span})
                    answer.append((done, value))
            return answer
        raise ValueError("unsupported expression " + kind)

    def block(self, statements, states):
        for statement in statements:
            states = [result for state in states if live(state.path) for result in self.stmt(statement, state)]
        return states

    def stmt(self, node, state):
        state.steps.append(node.get("span"))
        kind, span = node["kind"], node.get("span")
        self.host_abort_point(state, "statement " + kind, span)
        if kind in ("let", "assign"):
            # Assignment target reservation and old compound value precede RHS.
            old = state.env.get(node["binding"])
            answer = []
            for branch, value in self.expr(node["value"], state):
                if kind == "assign" and node["op"] is not None:
                    value = self.binary(branch, node["op"], old, value, node["type"], span)
                branch.env[node["binding"]] = value
                answer.append(branch)
            return answer
        if kind == "if":
            answer = []
            for branch, condition in self.expr(node["condition"], state):
                answer.extend(self.block(node["then"], [self.constrain(branch, condition)]))
                answer.extend(self.block(node["else"], [self.constrain(branch, self.negate(condition))]))
            return answer
        if kind == "return_none":
            state.status = "None"
            self.terminals.append(state)
            return []
        if kind == "push":
            answer = []
            for branch, buffer in self.expr(node["buffer"], state):
                for done, value in self.expr(node["value"], branch):
                    self.allocation(done, "list.push argument/receiver cloning and Vec growth", span)
                    # Actual Vec cannot append after usize::MAX; that is fatal host
                    # capacity failure, not an invented E_OVERFLOW Laser trap.
                    can_append = buffer.length < self.num(USIZE_MAX)
                    fatal = self.constrain(done, self.negate(can_append))
                    if live(fatal.path):
                        fatal.status, fatal.trap, fatal.span = "HostAbort", "capacity overflow", span
                        self.terminals.append(fatal)
                    done.path = self.both(done.path, can_append)
                    item = z3.Extract(7, 0, value) if self.symbolic and buffer.kind == "u8" else value
                    if self.symbolic:
                        contents = z3.Store(buffer.contents, buffer.length, item)
                    else:
                        contents = [*buffer.contents, item]
                    done.env[buffer.name] = Buffer(buffer.name, contents, buffer.length + self.num(1), buffer.kind)
                    done.pushes.append({"buffer": buffer.name, "index": buffer.length, "value": value, "span": span})
                    self.host_abort_point(done, "completed push writeback", span)
                    answer.append(done)
            return answer
        if kind == "for":
            answer = []
            for branch, start in self.expr(node["start"], state):
                for ready, end in self.expr(node["end"], branch):
                    if self.symbolic:
                        start, end = z3.simplify(start), z3.simplify(end)
                        if not z3.is_bv_value(start) or not z3.is_bv_value(end):
                            raise ValueError("complete expansion requires source-constant loop bounds")
                        lo, hi = start.as_signed_long(), end.as_signed_long()
                    else:
                        lo, hi = start, end
                    hi += int(node["inclusive"])
                    if hi - lo > 256:
                        raise ValueError("source loop exceeds experiment expansion resource limit; no proof claimed")
                    states = [ready]
                    for i in range(lo, hi):
                        for current in states:
                            current.env[node["binding"]] = self.num(i)
                        states = self.block(node["body"], states)
                    answer.extend(states)
            return answer
        raise ValueError("unsupported statement " + kind)

    def execute(self, body, env, path=True):
        active = self.block(body, [State(env, self.truth(True) if path is True else path)])
        for state in active:
            self.host_abort_point(state, "leave selected branch", None)
        return [*self.terminals, *[state for state in active if live(state.path)]]


def concrete_result(ir, branch, *, n=None, input=None, offset=1, output=None):
    """Successful-host differential API. Offset is absolute, immediately after tag.

    Result retains Continue/None/Trap/HostAbort, cursor, prior prefix, exact pushes,
    successful reads, and source spans. Host allocation aborts are not sampled.
    """
    machine = Machine(False)
    output = [] if output is None else copy.deepcopy(output)
    if branch == "encode":
        if type(n) is not int or not MIN_I64 <= n <= MAX_I64 or any(type(x) is not int or not 0 <= x <= 255 for x in output):
            raise ValueError("invalid typed encoder entry")
        env = {"n": n, "out": Buffer("out", output, len(output), "u8")}
        target = "out"
    elif branch == "decode":
        if not input or not 1 <= offset <= len(input) or input[offset - 1] != 2 or any(type(x) is not int or not 0 <= x <= 255 for x in input):
            raise ValueError("invalid selected decoder entry")
        env = {"input": Buffer("input", list(input), len(input), "u8"), "values": Buffer("values", output, len(output), "Value"), "offset": offset, "tag": 2}
        target = "values"
    else:
        raise ValueError("branch must be encode or decode")
    outcomes = machine.execute(ir[branch]["body"], env)
    selected = [state for state in outcomes if live(state.path)]
    if len(selected) != 1:
        raise ValueError("concrete interpretation did not produce exactly one outcome")
    state = selected[0]
    return {"status": state.status, "trap": state.trap, "offset": state.env.get("offset"),
            "output": state.env[target].contents, "pushes": state.pushes,
            "reads": state.reads, "span": state.span, "steps": state.steps}


def concrete_batch(ir, request):
    """Use the independent Pilot oracle's JSON case schema without an IR rebase."""
    answers = []
    for case in request["cases"]:
        branch = case["kind"]
        arguments = {"output": case.get("output", [])}
        if branch == "encode":
            arguments["n"] = int(case["n"])
        else:
            arguments.update(input=case["input"], offset=int(case["offset"]))
        result = concrete_result(ir, branch, **arguments)
        output = [{"kind": "Int", "value": str(value["Int"])}
                  if isinstance(value, dict) and set(value) == {"Int"} else value for value in result["output"]]
        answers.append({"status": result["status"], "trap": result["trap"],
                        "offset": str(result["offset"]) if result["offset"] is not None else None,
                        "output": output, "input": case.get("input"), "span": result["span"],
                        "reads": result["reads"], "pushes": result["pushes"]})
    return {"schema": "laser-complete-concrete-model-v1", "ir_sha256": ir["ir_sha256"], "cases": answers}


if __name__ == "__main__":
    import argparse
    import sys
    parser = argparse.ArgumentParser()
    parser.add_argument("--ir", required=True)
    parser.add_argument("--cases", default="-")
    arguments = parser.parse_args()
    request = json.load(sys.stdin) if arguments.cases == "-" else json.loads(Path(arguments.cases).read_text())
    print(json.dumps(concrete_batch(load_ir(arguments.ir), request)))
