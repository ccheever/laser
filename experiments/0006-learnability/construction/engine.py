"""Bounded editor/checker and interpreter; no generated host-language execution."""

import copy
import hashlib
import json


VERSION = "construction-1"
TYPES = ("Int", "Bool", "Str", "ListInt")


class Rejected(ValueError):
    pass


def digest(value):
    return hashlib.sha256(json.dumps(value, sort_keys=True, separators=(",", ":")).encode()).hexdigest()


def hole():
    return {"op": "hole"}


def lit(value):
    return {"op": "lit", "value": value}


def var(name="x"):
    return {"op": "var", "name": name}


def binary(op, left, right):
    return {"op": op, "left": left, "right": right}


def fields(node, names):
    if set(node) != {"op", *names}:
        raise Rejected("invalid fields for " + str(node.get("op")))


def check(expr, input_type, output_type, resource=False, broken_resource=False):
    """Flow facts are conservative across holes; complete acceptance is exact."""
    facts = []
    count = [0]

    def walk(node, expected, env, ownership, path, depth):
        count[0] += 1
        if count[0] > 128 or depth > 20 or not isinstance(node, dict):
            raise Rejected("bounded AST required (128 nodes, depth 20)")
        op = node.get("op")
        if not isinstance(op, str):
            raise Rejected("missing operation")
        if op == "hole":
            fields(node, [])
            facts.append({"path": path, "expected": expected, "resource": ownership,
                          "names": dict(env), "effects": ["fake-handle"] if resource else []})
            return ("unknown" if ownership == "owned" else ownership), False
        if op == "lit":
            fields(node, ["value"])
            value = node["value"]
            actual = "Bool" if type(value) is bool else "Int" if type(value) is int else "Str" if type(value) is str else None
            if actual == "Int" and abs(value) > 100:
                raise Rejected("literal outside +/-100")
            if actual == "Str" and len(value) > 16:
                raise Rejected("string literal too large")
            if actual != expected:
                raise Rejected("literal expected " + expected)
            return ownership, True
        if op == "var":
            fields(node, ["name"])
            if not isinstance(node["name"], str) or env.get(node["name"]) != expected:
                raise Rejected("name/type mismatch; expected " + expected)
            return ownership, True
        if op in ("add", "sub", "mul", "mod", "eq", "lt"):
            fields(node, ["left", "right"])
            actual = "Bool" if op in ("eq", "lt") else "Int"
            if expected != actual:
                raise Rejected(op + " returns " + actual)
            own, a = walk(node["left"], "Int", env, ownership, path + ["left"], depth + 1)
            own, b = walk(node["right"], "Int", env, own, path + ["right"], depth + 1)
            return own, a and b
        if op == "if":
            fields(node, ["cond", "then", "else"])
            own, a = walk(node["cond"], "Bool", env, ownership, path + ["cond"], depth + 1)
            left, b = walk(node["then"], expected, env, own, path + ["then"], depth + 1)
            right, c = walk(node["else"], expected, env, own, path + ["else"], depth + 1)
            if b and c and left != right and not broken_resource:
                raise Rejected("resource state differs across branches")
            return (left if left == right else "unknown"), a and b and c
        if op == "let":
            fields(node, ["value", "body"])
            own, a = walk(node["value"], "Int", env, ownership, path + ["value"], depth + 1)
            own, b = walk(node["body"], expected, dict(env, v="Int"), own, path + ["body"], depth + 1)
            return own, a and b
        if op in ("map", "filter"):
            fields(node, ["xs", "body"])
            if expected != "ListInt":
                raise Rejected(op + " returns ListInt")
            own, a = walk(node["xs"], "ListInt", env, ownership, path + ["xs"], depth + 1)
            # Callback repetition cannot have access to an affine handle.
            out, b = walk(node["body"], "Int" if op == "map" else "Bool", dict(env, it="Int"),
                          "unavailable", path + ["body"], depth + 1)
            return own, a and b
        if op in ("abs", "parse_digit", "sum", "len"):
            fields(node, ["value"])
            if expected != "Int":
                raise Rejected(op + " returns Int")
            child_type = "Str" if op == "parse_digit" else "ListInt" if op in ("sum", "len") else "Int"
            return walk(node["value"], child_type, env, ownership, path + ["value"], depth + 1)
        if op == "read":
            fields(node, [])
            if expected != "Int" or not resource or ownership in ("closed", "unavailable"):
                if not broken_resource:
                    raise Rejected("read requires owned handle and Int result")
            return ownership, True
        if op == "release":
            fields(node, ["value"])
            if not resource or ownership in ("closed", "unavailable"):
                if not broken_resource:
                    raise Rejected("release requires owned handle")
            own, complete = walk(node["value"], expected, env, ownership, path + ["value"], depth + 1)
            if own == "closed" and not broken_resource:
                raise Rejected("handle already consumed in release value")
            return "closed", complete
        raise Rejected("unsupported operation " + op)

    own, complete = walk(expr, output_type, {"x": input_type}, "owned" if resource else "unavailable", [], 0)
    if complete and resource and own != "closed" and not broken_resource:
        raise Rejected("complete body leaks handle")
    return {"status": "checked" if complete else "incomplete", "holes": facts,
            "resource_exit": own, "nodes": count[0]}


def evaluate(expr, value, resource=False):
    """Independent runtime flow checks; even a broken checker cannot cause effects."""
    owned = [resource]
    trace = []
    fuel = [4096]

    def run(node, env):
        fuel[0] -= 1
        if fuel[0] < 0:
            raise Rejected("evaluation fuel exhausted")
        op = node["op"]
        if op == "hole":
            raise Rejected("incomplete; execution reached a hole")
        if op == "lit":
            result = node["value"]
        elif op == "var":
            result = env[node["name"]]
        elif op in ("add", "sub", "mul", "mod", "eq", "lt"):
            left, right = run(node["left"], env), run(node["right"], env)
            if op == "add": result = left + right
            elif op == "sub": result = left - right
            elif op == "mul": result = left * right
            elif op == "mod":
                if right == 0: raise Rejected("zero divisor")
                result = left % right
            elif op == "eq": result = left == right
            else: result = left < right
        elif op == "if":
            result = run(node["then"] if run(node["cond"], env) else node["else"], env)
        elif op == "let":
            result = run(node["body"], dict(env, v=run(node["value"], env)))
        elif op in ("map", "filter"):
            xs = run(node["xs"], env)
            if op == "map": result = [run(node["body"], dict(env, it=item)) for item in xs]
            else: result = [item for item in xs if run(node["body"], dict(env, it=item))]
        elif op in ("abs", "sum", "len", "parse_digit"):
            child = run(node["value"], env)
            if op == "abs": result = abs(child)
            elif op == "sum": result = sum(child)
            elif op == "len": result = len(child)
            else: result = ord(child) - ord("0") if len(child) == 1 and "0" <= child <= "9" else -1
        elif op == "read":
            if not owned[0]: raise Rejected("runtime read of closed handle")
            trace.append("read")
            result = value
        elif op == "release":
            result = run(node["value"], env)
            if not owned[0]: raise Rejected("runtime double release")
            owned[0] = False
            trace.append("close")
        else:
            raise Rejected("unsupported runtime operation")
        if type(result) is int and abs(result) > 1000000:
            raise Rejected("integer result bound")
        if isinstance(result, list) and len(result) > 16:
            raise Rejected("list result bound")
        return result

    result = run(expr, {"x": value})
    if owned[0]:
        raise Rejected("runtime leaked handle")
    return {"value": result, "trace": trace}


def revision(state):
    return digest({key: state[key] for key in ("task", "generation", "input_type", "output_type", "resource", "contract", "expr")})


def start(task):
    state = {"task": task["id"], "generation": 0, "input_type": task["input_type"],
             "output_type": task["output_type"], "resource": task["resource"],
             "contract": 0, "expr": copy.deepcopy(task.get("initial", hole())),
             "checked": None, "evidence": [], "history": []}
    state["revision"] = revision(state)
    state["analysis"] = check(state["expr"], state["input_type"], state["output_type"], state["resource"])
    if state["analysis"]["status"] == "checked":
        state["checked"] = {"revision": state["revision"], "expr": copy.deepcopy(state["expr"])}
    return state


def replace(expr, path, new_expr):
    if not isinstance(path, list) or len(path) > 20 or any(not isinstance(p, str) for p in path):
        raise Rejected("path must be a bounded array of field names")
    if not path:
        return copy.deepcopy(new_expr)
    cursor = expr
    for field in path[:-1]:
        if not isinstance(cursor, dict) or field not in cursor or not isinstance(cursor[field], dict):
            raise Rejected("path does not address an expression")
        cursor = cursor[field]
    if not isinstance(cursor, dict) or path[-1] not in cursor or not isinstance(cursor[path[-1]], dict):
        raise Rejected("path does not address an expression")
    cursor[path[-1]] = copy.deepcopy(new_expr)
    return expr


# @ref LLP 0006.029#keep-editor-state-execution-and-evidence-distinct — edits never promote stale observations
def apply(task, state, actions):
    original = copy.deepcopy(state)
    try:
        if state["task"] != task["id"] or state["revision"] != revision(state):
            raise Rejected("state identity mismatch")
        if not isinstance(actions, list) or not 1 <= len(actions) <= 32:
            raise Rejected("batch requires 1..32 actions")
        candidate = copy.deepcopy(state["expr"])
        for action in actions:
            if not isinstance(action, dict) or set(action) != {"revision", "path", "expr"}:
                raise Rejected("action fields: revision, path, expr")
            if action["revision"] != state["revision"]:
                raise Rejected("stale revision; retry against " + state["revision"])
            candidate = replace(candidate, action["path"], action["expr"])
        analysis = check(candidate, state["input_type"], state["output_type"], state["resource"])
        if candidate == state["expr"]:
            raise Rejected("no change")
        updated = copy.deepcopy(state)
        updated["history"] = (updated["history"] + [{"expr": state["expr"], "revision": state["revision"]}])[-16:]
        updated["expr"] = candidate
        updated["generation"] += 1
        updated["revision"] = revision(updated)
        updated["analysis"] = analysis
        for evidence in updated["evidence"]:
            evidence["state"] = "stale"
        if analysis["status"] == "checked":
            updated["checked"] = {"revision": updated["revision"], "expr": copy.deepcopy(candidate)}
        return {"state": updated, "accepted": True, "feedback": public_feedback(updated)}
    except (Rejected, TypeError, KeyError, RecursionError) as error:
        return {"state": original, "accepted": False, "feedback": {"outcome": "rejected", "reason": str(error),
                "current": public_feedback(original)}}


def public_feedback(state):
    analysis = state["analysis"]
    return {"outcome": analysis["status"], "revision": state["revision"],
            "expr": state["expr"], "obligations": analysis["holes"],
            "resource_exit": analysis["resource_exit"],
            "checked_revision": state["checked"]["revision"] if state["checked"] else None,
            "tests": "pending" if analysis["status"] == "checked" else "not_run",
            "frontier": frontier(state)}


def frontier(state):
    offered = []
    for fact in state["analysis"]["holes"][:8]:
        typ = fact["expected"]
        templates = ["if", "var"]
        if typ == "Int": templates += ["lit", "add", "sub", "mul", "abs", "parse_digit", "sum", "len"]
        if typ == "Bool": templates += ["lit", "eq", "lt"]
        if typ == "Str": templates += ["lit"]
        if typ == "ListInt": templates += ["map"]
        if fact["resource"] == "owned": templates += ["read", "release"]
        offered.append({"path": fact["path"], "expected": typ, "families": templates,
                        "note": "type-directed candidates only; check child obligations; checked patch escape available"})
    return offered


def change_signature(state, new_input_type):
    """Fixture-only signature steering; invalidates exact dependencies immediately."""
    if new_input_type not in TYPES:
        raise Rejected("unsupported signature")
    updated = copy.deepcopy(state)
    updated["input_type"] = new_input_type
    updated["contract"] += 1
    updated["generation"] += 1
    updated["revision"] = revision(updated)
    for record in updated["evidence"]:
        record["state"] = "stale"
    try:
        updated["analysis"] = check(updated["expr"], new_input_type, updated["output_type"], updated["resource"])
    except Rejected as error:
        updated["analysis"] = {"status": "invalid", "holes": [], "resource_exit": "unknown", "reason": str(error)}
    return updated


def attach_evidence(state, record, oracle_version, broken=False):
    updated = copy.deepcopy(state)
    fresh = record.get("revision") == state["revision"] and record.get("oracle") == oracle_version
    item = copy.deepcopy(record)
    item["state"] = record["outcome"] if fresh or broken else "stale"
    updated["evidence"].append(item)
    return updated
