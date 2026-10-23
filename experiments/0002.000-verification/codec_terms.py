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
    check = ["binary", "<", ["binary", "-", ["len", ["var", "input"]], ["var", "offset"]], ["int", 8]]
    if ir["decode"]["required_remaining"] != 8 or ir["decode"]["check"] != check:
        raise ValueError("frozen eight-byte decoder requires the exact remaining-length check <8")
    if ir["decode"]["offset_after_high"] != 1 or ir["decode"]["offset_per_step"] != 1:
        raise ValueError("decoder payload cursor differs from frozen model")
    roles = {
        "encode.shift": {"n", "i"},
        "encode.byte": {"n", "i", "shift"},
        "encode.emit": {"n", "i", "shift", "byte"},
        "decode.high": set(),
        "decode.init": {"high"},
        "decode.step": {"high", "n", "i"},
    }
    for role, allowed in roles.items():
        section, field = role.split(".")
        validate_kernel_expression(ir[section][field], allowed, role)
    return ir


def validate_kernel_expression(expr, allowed, role):
    if not isinstance(expr, list) or not expr:
        raise ValueError(f"malformed kernel expression in {role}")
    kind = expr[0]
    if kind == "int" and len(expr) == 2 and type(expr[1]) is int:
        return
    if kind == "var" and len(expr) == 2:
        if expr[1] not in allowed:
            raise ValueError(f"unsupported direct variable {expr[1]} in {role}; offset is payload-relative only inside input[offset]")
        return
    if kind == "index":
        if not role.startswith("decode.") or expr != ["index", ["var", "input"], ["var", "offset"]]:
            raise ValueError("only canonical decoder input[offset] is supported")
        return
    if kind == "binary" and len(expr) == 4 and expr[1] in ("+", "-", "*", ">>", "&", "^", "==", ">=", "<"):
        children = expr[2:]
    elif kind == "cast" and len(expr) == 3 and expr[1] in ("i64", "u8"):
        children = expr[2:]
    elif kind == "if" and len(expr) == 4:
        children = expr[1:]
    else:
        raise ValueError(f"unsupported source kernel expression in {role}: {expr!r}")
    for child in children:
        validate_kernel_expression(child, allowed, role)


def ir_hash(ir):
    return hashlib.sha256(json.dumps(ir, sort_keys=True, separators=(",", ":")).encode()).hexdigest()


def evaluate(expr, env, engine, role, path=()):
    type_name = engine.types.get((role, tuple(path)))
    kind = expr[0]
    if kind == "int":
        return engine.number(expr[1])
    if kind == "var":
        if expr[1] in ("offset", "input"):
            raise ValueError("payload-relative cursor/input cannot be used as a direct numeric expression")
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
        if expr != ["index", ["var", "input"], ["var", "offset"]] or not role.startswith("decode."):
            raise ValueError("only canonical decoder input[offset] is supported")
        index = env["offset"]
        if type(index) is not int or not 0 <= index < 8:
            raise ValueError("only the concrete eight-byte payload cursor is supported")
        return env["input"][index]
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
