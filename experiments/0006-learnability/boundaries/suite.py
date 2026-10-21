"""Safe JSON state-transition suite; no model calls or import-time work."""

import copy
import hashlib
import importlib.util
import json
from pathlib import Path


def task_data():
    spec = importlib.util.spec_from_file_location("boundary_fixtures", Path(__file__).with_name("fixtures.py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module.tasks()


def language():
    return '''Return ONLY strict JSON: {"fields": {each_required_output_name: expression}}.
Expressions: integer/boolean/string literals; ["get", input_name];
["if", condition, yes, no]; ["not", boolean]; or binary [op, a, b].
Binary ops: eq (same scalar type), lt/le (integers), and/or (booleans),
add/sub/mul/div/band (integers). div is floor division. No other operations.
All required output fields must be present and no extra keys are allowed.
No variable declarations or intermediate bindings. Repeat expressions as needed.
Maximum 500 nodes, depth 40, response 32768 UTF-8 bytes; integer magnitude < 2^63.
Use only declared inputs. The grader evaluates your program on unseen inputs.
Example unrelated to these tasks: {"fields":{"doubled":["mul",2,["get","n"]]}}.'''


def cases():
    result = []
    for task in task_data():
        base = f"Task {task['id']} ({task['category']}).\n{task['rules']}\nInputs: {', '.join(task['inputs'])}.\nOutputs: {', '.join(task['outputs'])}.\n"
        for arm in ("ordinary", "curated", "explicit"):
            if arm == "ordinary":
                context = "Repository context: UI theme is slate; build artifact prefix is amber; documentation timezone is UTC. These facts have no effect on this function.\n" + base
            elif arm == "curated":
                context = "Curated local context. Omitted only irrelevant UI theme, build artifact prefix, and documentation timezone. No behavioral requirement omitted.\n" + base
            else:
                context = "Explicit local interface. Omitted only irrelevant UI theme, build artifact prefix, and documentation timezone. No behavioral requirement omitted.\n" + base + "Boundary declaration (restatement of the rules above): " + task["boundary"] + "\n"
            result.append({"id": f"boundaries/{task['id']}/{arm}", "task": task["id"],
                           "study": "boundaries", "arm": arm,
                           "prompt": context + language()})
    return result


def unique_pairs(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError("duplicate JSON key")
        result[key] = value
    return result


def reject_constant(value):
    raise ValueError("non-JSON number")


def check_tree(node, inputs, budget, depth=0):
    budget[0] += 1
    if budget[0] > 500 or depth > 40:
        raise ValueError("expression budget exceeded")
    if type(node) in (str, bool, int):
        if type(node) is int and abs(node) >= 2**63:
            raise ValueError("integer outside bound")
        return
    if not isinstance(node, list) or not node or not isinstance(node[0], str):
        raise ValueError("expression must be scalar or operation array")
    op = node[0]
    arities = {"get": 1, "if": 3, "not": 1, "eq": 2, "lt": 2, "le": 2,
               "and": 2, "or": 2, "add": 2, "sub": 2, "mul": 2, "div": 2, "band": 2}
    if op not in arities or len(node) != arities[op] + 1:
        raise ValueError("unknown operation or wrong arity")
    if op == "get":
        if type(node[1]) is not str or node[1] not in inputs:
            raise ValueError("unknown input")
        return
    for child in node[1:]:
        check_tree(child, inputs, budget, depth + 1)


def require(value, wanted):
    if type(value) is not wanted:
        raise ValueError("scalar type mismatch")
    return value


def evaluate(node, env):
    if not isinstance(node, list):
        return node
    op = node[0]
    if op == "get":
        return env[node[1]]
    if op == "if":
        condition = require(evaluate(node[1], env), bool)
        return evaluate(node[2] if condition else node[3], env)
    a = evaluate(node[1], env)
    if op == "not":
        return not require(a, bool)
    b = evaluate(node[2], env)
    if op == "eq":
        if type(a) is not type(b):
            raise ValueError("equality type mismatch")
        return a == b
    if op in ("and", "or"):
        require(a, bool)
        require(b, bool)
        return (a and b) if op == "and" else (a or b)
    require(a, int)
    require(b, int)
    if op == "lt":
        return a < b
    if op == "le":
        return a <= b
    if op == "add":
        result = a + b
    elif op == "sub":
        result = a - b
    elif op == "mul":
        result = a * b
    elif op == "div":
        if b == 0:
            raise ValueError("division by zero")
        result = a // b
    else:
        result = a & b
    if abs(result) >= 2**63:
        raise ValueError("integer result outside bound")
    return result


def grade(case_id, response_text):
    try:
        case = next(case for case in cases() if case["id"] == case_id)
        task = next(task for task in task_data() if task["id"] == case["task"])
        if not isinstance(response_text, str) or len(response_text.encode("utf-8")) > 32768:
            raise ValueError("response exceeds text budget")
        program = json.loads(response_text, object_pairs_hook=unique_pairs, parse_constant=reject_constant)
        if type(program) is not dict or set(program) != {"fields"}:
            raise ValueError("outer keys must be fields only")
        fields = program["fields"]
        if type(fields) is not dict or set(fields) != set(task["outputs"]):
            raise ValueError("output fields mismatch")
        budget = [0]
        for expr in fields.values():
            check_tree(expr, task["inputs"], budget)
        failures = []
        for index, (inputs, expected) in enumerate(task["rows"]):
            env = dict(zip(task["inputs"], inputs))
            actual = [evaluate(fields[name], env) for name in task["outputs"]]
            if any(type(a) is not type(e) or a != e for a, e in zip(actual, expected)):
                failures.append({"fixture": index, "expected": expected, "actual": actual})
        return {"passed": not failures, "details": {"fixtures": len(task["rows"]), "failures": failures}}
    except (ValueError, TypeError, KeyError, StopIteration, RecursionError, OverflowError) as error:
        return {"passed": False, "details": {"error": str(error) or type(error).__name__}}


def solutions():
    def v(name):
        return ["get", name]
    def when(condition, yes, no):
        return ["if", condition, yes, no]
    def both(a, b):
        return ["and", a, b]
    ledger_ok = both(["eq", v("invoice_user"), v("acting_user")],
                     both(["le", 0, v("amount_cents")], ["le", v("amount_cents"), v("balance_cents")]))
    callback_ok = both(["not", v("closed")], ["eq", v("event_version"), v("current_version")])
    codec_ok = both(["le", v("count_words"), 4096],
                    ["le", ["add", 4, ["mul", 2, v("count_words")]], v("frame_bytes")])
    seconds = ["div", ["add", v("duration_ms"), 999], 1000]
    duration_ok = both(["le", 0, v("duration_ms")], ["le", seconds, 4294967295])
    available = both(v("owned"), both(["not", v("already_closed")], ["not", v("transferred")]))
    terminal = ["or", v("completed"), v("cancelled")]
    handle_ok = both(v("ack"), both(["eq", v("generation"), v("sent_generation")],
                    ["eq", ["band", v("requested_rights"), v("held_rights")], v("requested_rights")]))
    return {
        "ledger": {"fields": {"debit_id": when(ledger_ok, v("from_id"), -1),
                   "credit_id": when(ledger_ok, v("to_id"), -1),
                   "amount_cents": when(ledger_ok, when(["eq", v("from_id"), v("to_id")], 0, v("amount_cents")), 0)}},
        "callback": {"fields": {"applied": callback_ok, "payload": when(callback_ok, v("event_payload"), v("current_payload"))}},
        "codec": {"fields": {"ok": codec_ok, "allocation_bytes": when(codec_ok, ["mul", 2, v("count_words")], 0)}},
        "duration": {"fields": {"ok": duration_ok, "seconds": when(duration_ok, seconds, 0)}},
        "cleanup": {"fields": {"close": both(available, terminal), "retain": both(available, ["not", terminal])}},
        "handle": {"fields": {"owner": when(handle_ok, "remote", "local"),
                   "rights": when(handle_ok, v("requested_rights"), v("held_rights")), "close_local": handle_ok}},
    }


def replace(node, old, new):
    if node == old:
        return copy.deepcopy(new)
    if isinstance(node, list):
        return [replace(child, old, new) for child in node]
    if isinstance(node, dict):
        return {key: replace(value, old, new) for key, value in node.items()}
    return node


def wrong_controls():
    gold = solutions()
    swapped = copy.deepcopy(gold["ledger"])
    swapped["fields"]["debit_id"], swapped["fields"]["credit_id"] = swapped["fields"]["credit_id"], swapped["fields"]["debit_id"]
    return [
        ("ledger", "same-domain swapped accounts", swapped),
        ("ledger", "cross-domain ID in right-shaped output", replace(gold["ledger"], ["get", "from_id"], ["get", "acting_user"])),
        ("callback", "stale pre-reentry version", replace(gold["callback"], ["get", "current_version"], ["get", "before_version"])),
        ("callback", "ignore closed", replace(gold["callback"], ["not", ["get", "closed"]], True)),
        ("codec", "word/byte confusion", replace(gold["codec"], ["mul", 2, ["get", "count_words"]], ["get", "count_words"])),
        ("codec", "same-typed wrong header constant", replace(gold["codec"], 4, 3)),
        ("duration", "stale floor requirement", replace(gold["duration"], ["add", ["get", "duration_ms"], 999], ["get", "duration_ms"])),
        ("duration", "wrong scale", replace(gold["duration"], 1000, 100)),
        ("cleanup", "close transferred handle", replace(gold["cleanup"], ["not", ["get", "transferred"]], True)),
        ("cleanup", "double close", replace(gold["cleanup"], ["not", ["get", "already_closed"]], True)),
        ("handle", "stale generation accepted", replace(gold["handle"], ["eq", ["get", "generation"], ["get", "sent_generation"]], True)),
        ("handle", "rights escalation accepted", replace(gold["handle"], ["eq", ["band", ["get", "requested_rights"], ["get", "held_rights"]], ["get", "requested_rights"]], True)),
    ]


def validate():
    positive = []
    negative = []
    for task, solution in solutions().items():
        for arm in ("ordinary", "curated", "explicit"):
            key = f"boundaries/{task}/{arm}"
            positive.append({"case": key, **grade(key, json.dumps(solution))})
    for task, name, solution in wrong_controls():
        key = f"boundaries/{task}/ordinary"
        result = grade(key, json.dumps(solution))
        negative.append({"task": task, "control": name, "rejected": not result["passed"], "details": result["details"]})
    malformed = ["{}", "not JSON", '{"fields":{},"fields":{}}',
                 '{"fields":{"ok":true,"seconds":["get","unknown"]}}',
                 '{"fields":{"ok":1,"seconds":0}}',
                 '{"fields":{"ok":true,"seconds":["div",1,0]}}',
                 '{"fields":{"ok":true,"seconds":NaN}}']
    malformed_results = [not grade("boundaries/duration/ordinary", value)["passed"] for value in malformed]
    source_hashes = {path.name: hashlib.sha256(path.read_bytes()).hexdigest()
                     for path in sorted(Path(__file__).parent.glob("*.py"))}
    return {"passed": all(row["passed"] for row in positive) and all(row["rejected"] for row in negative) and all(malformed_results),
            "case_count": len(cases()), "fixture_count_per_arm": sum(len(task["rows"]) for task in task_data()),
            "positive_controls": positive, "negative_controls": negative,
            "malformed_controls_rejected": malformed_results, "source_sha256": source_hashes,
            "evidence_kind": "deterministic checker validation; no model trials"}


if __name__ == "__main__":
    print(json.dumps(validate(), indent=2))
