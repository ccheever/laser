"""Frozen matched tasks, safe response API, and independent finite oracles."""

import copy
import importlib.util
import json
from pathlib import Path


def _engine():
    spec = importlib.util.spec_from_file_location("construction_engine", Path(__file__).with_name("engine.py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def tasks():
    e = _engine()
    return [
        {"id": "clamp", "input_type": "Int", "output_type": "Int", "resource": False,
         "requirement": "Return x clamped to the inclusive interval 0..9.", "examples": [[-2, 0], [4, 4], [12, 9]]},
        {"id": "digit", "input_type": "Str", "output_type": "Int", "resource": False,
         "requirement": "Decode exactly one ASCII decimal digit to its integer. Return -1 for every other string.",
         "examples": [["3", 3], ["12", -1], ["x", -1]]},
        {"id": "callback", "input_type": "ListInt", "output_type": "ListInt", "resource": False,
         "requirement": "Preserve order, remove strictly negative entries, and double each remaining entry.",
         "examples": [[[-2, 0, 3], [0, 6]], [[], []]]},
        {"id": "cleanup", "input_type": "Int", "output_type": "Int", "resource": True,
         "requirement": "Read the simulated handle exactly once, return the absolute value of its payload, and close it exactly once after that read. x is the payload, but direct x access does not satisfy the required read trace.",
         "examples": [[-3, 3], [0, 0], [2, 2]]},
        {"id": "branch", "input_type": "Int", "output_type": "Int", "resource": True,
         "requirement": "Read the simulated handle exactly once. Return 1 for a negative payload, 0 for zero, and 2 for positive. Close exactly once after the read on every branch.",
         "examples": [[-3, 1], [0, 0], [2, 2]]},
        {"id": "adjust", "input_type": "Int", "output_type": "Int", "resource": False,
         "requirement": "The current function adds one. Change it to return twice x plus one.",
         "examples": [[-2, -3], [0, 1], [3, 7]], "initial": e.binary("add", e.var(), e.lit(1))},
    ]


def task_by_id(task_id):
    for task in tasks():
        if task["id"] == task_id:
            return task
    raise ValueError("unknown task")


def oracle_version():
    e = _engine()
    # Includes fixture/oracle implementation changes, not only a manually bumped label.
    return e.digest(Path(__file__).read_text())


def fixtures(task_id):
    if task_id == "digit":
        return ["", " ", "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "-1", "a", "９", "3 ", "\n"]
    if task_id == "callback":
        return [[], [-3], [0], [4], [-2, 0, 3], [3, -1, 2, -3], [0, 0], [-4, -2], [5, 3, 1], [-1, 2, -1, 2]]
    return list(range(-8, 16))


def oracle(task_id, value):
    """Direct requirements implementation; does not traverse or translate candidate AST."""
    if task_id == "clamp":
        return max(0, min(9, value))
    if task_id == "digit":
        table = dict(zip("0123456789", range(10)))
        return table.get(value, -1)
    if task_id == "callback":
        return [item * 2 for item in value if item >= 0]
    if task_id == "cleanup":
        return -value if value < 0 else value
    if task_id == "branch":
        return 1 if value < 0 else 2 if value > 0 else 0
    if task_id == "adjust":
        return value + value + 1
    raise ValueError("unknown oracle")


def grade_state(task_id, state):
    e = _engine()
    task = task_by_id(task_id)
    try:
        for key in ("input_type", "output_type", "resource"):
            if state[key] != task[key]:
                raise e.Rejected("fixed contract changed")
        if state["contract"] != 0 or state["task"] != task_id or state["revision"] != e.revision(state):
            raise e.Rejected("fixed task/revision changed")
        analysis = e.check(state["expr"], task["input_type"], task["output_type"], task["resource"])
        if analysis["status"] != "checked":
            return {"passed": False, "details": {"status": "incomplete", "checked": False, "tests_run": 0}}
        failures = []
        inputs = fixtures(task_id)
        for value in inputs:
            try:
                actual = e.evaluate(state["expr"], value, task["resource"])
                expected = oracle(task_id, value)
                same_value = type(actual["value"]) is type(expected) and actual["value"] == expected
                same_trace = actual["trace"] == (["read", "close"] if task["resource"] else [])
                if not same_value or not same_trace:
                    failures.append({"input": value, "expected": expected, "actual": actual})
            except (e.Rejected, KeyError, TypeError, ValueError, OverflowError) as error:
                failures.append({"input": value, "error": str(error)})
        return {"passed": not failures, "details": {"status": "tested" if not failures else "failed",
                "checked": True, "tests_run": len(inputs), "failures": failures,
                "revision": state["revision"], "oracle": oracle_version(),
                "scope": "finite fixtures only; no general correctness claim"}}
    except (e.Rejected, TypeError, KeyError, RecursionError) as error:
        return {"passed": False, "details": {"status": "rejected", "checked": False, "reason": str(error)}}


def test_record(task_id, state):
    grade = grade_state(task_id, state)
    return {"revision": state["revision"], "oracle": oracle_version(),
            "outcome": "tested" if grade["passed"] else grade["details"]["status"], "grade": grade}


def parse_response(response_text):
    if not isinstance(response_text, str) or len(response_text.encode()) > 32768:
        raise ValueError("response must be JSON text at most 32 KiB")

    def no_duplicates(pairs):
        result = {}
        for key, value in pairs:
            if key in result:
                raise ValueError("duplicate JSON key")
            result[key] = value
        return result

    def no_constant(value):
        raise ValueError("non-finite JSON constant " + value)

    value = json.loads(response_text, object_pairs_hook=no_duplicates, parse_constant=no_constant)
    if not isinstance(value, dict):
        raise ValueError("response must be an object")
    return value


def split_case(case_id):
    task_id, arm = case_id.rsplit("/", 1)
    if arm not in ("whole", "batch"):
        raise ValueError("unknown arm")
    return task_id, arm


def start(task):
    return _engine().start(task_by_id(task) if isinstance(task, str) else task)


def apply(task, state, actions):
    return _engine().apply(task_by_id(task) if isinstance(task, str) else task, state, actions)


def begin(case_id):
    task_id, arm = split_case(case_id)
    return start(task_id)


def step(case_id, state, response_text):
    task_id, arm = split_case(case_id)
    try:
        payload = parse_response(response_text)
        if arm == "whole":
            if set(payload) != {"expr"}:
                raise ValueError("whole response has exactly expr")
            actions = [{"revision": state["revision"], "path": [], "expr": payload["expr"]}]
        else:
            if set(payload) != {"actions"}:
                raise ValueError("batch response has exactly actions")
            actions = payload["actions"]
        result = apply(task_id, state, actions)
        updated = result["state"]
        return {"state": updated, "feedback": json.dumps(result["feedback"], sort_keys=True),
                "complete": updated["analysis"]["status"] == "checked", "accepted_move": result["accepted"]}
    except (ValueError, TypeError, KeyError, RecursionError) as error:
        return {"state": copy.deepcopy(state), "feedback": json.dumps({"outcome": "rejected", "reason": str(error)}),
                "complete": state["analysis"]["status"] == "checked", "accepted_move": False}


def finish(case_id, state):
    task_id, arm = split_case(case_id)
    return grade_state(task_id, state)


def grade(case_id, response_text):
    result = step(case_id, begin(case_id), response_text)
    final = finish(case_id, result["state"])
    if not result["accepted_move"]:
        final["passed"] = False
        final["details"]["submission"] = "rejected or no change"
    return final


def language_documentation():
    return """Bounded JSON expression language (no Python/code execution):
Every expression is an object with exactly these fields. op is one of:
hole: {op:'hole'} (incomplete; cannot run).
lit: {op:'lit',value: integer|boolean|string}; integer +/-100, string <=16.
var: {op:'var',name:'x'|'it'|'v'}; x has input type; it is Int in callbacks;
v is Int in the body of let. No other names.
add/sub/mul/mod: {op:OP,left:IntExpr,right:IntExpr}->Int (mod zero traps).
eq/lt: same fields and Int operands -> Bool.
if: {op:'if',cond:BoolExpr,then:Expr,else:Expr}; branches have result type.
abs: {op:'abs',value:IntExpr}->Int.
parse_digit: {op:'parse_digit',value:StrExpr}->Int; single ASCII digit or -1.
map: {op:'map',xs:ListIntExpr,body:IntExpr}->ListInt; body uses it.
filter: {op:'filter',xs:ListIntExpr,body:BoolExpr}->ListInt; keeps true entries.
sum/len: {op:OP,value:ListIntExpr}->Int.
let: {op:'let',value:IntExpr,body:Expr}; binds v while evaluating body.
read: {op:'read'}->Int; borrows simulated handle, records one read.
release: {op:'release',value:Expr}->same type; evaluates value THEN closes.
Only resource tasks own a fake handle. Complete bodies must close on every
branch exactly once. No read/release after close; callbacks cannot use handle.
Binary operands evaluate left to right. if evaluates one branch. Holes carry
unknown facts and cannot earn complete checks or test passes. Result bound
+/-1,000,000; list bound 16; trees <=128 nodes/depth20. No general recursion.
Generic frontier suggestions are optional, incomplete action families, not an
enumeration or a solver. filter/mod/let remain legal via any checked patch.
Use JSON double quotes; the single quotes above only explain field shapes.
Example expression adding two: {"op":"add","left":{"op":"var","name":"x"},"right":{"op":"lit","value":2}}.
"""


def cases():
    e = _engine()
    result = []
    for task in tasks():
        initial = e.start(task)
        shared = ("Implement the required bounded function. All requirements are fixed.\n"
                  + json.dumps({key: task[key] for key in ("id", "input_type", "output_type", "resource", "requirement", "examples")}, sort_keys=True)
                  + "\n" + language_documentation()
                  + "\nInitial checked context (same facts in both arms):\n" + json.dumps(e.public_feedback(initial), sort_keys=True)
                  + "\nStatic checks do not establish behavioral correctness. Private finite tests are not repair feedback.\n")
        for arm in ("whole", "batch"):
            if arm == "whole":
                framing = 'Return only strict JSON {"expr": EXPR}, replacing the whole expression. You have all typed APIs and context above. You may submit another full expression after public checker feedback.'
            else:
                framing = ('Return only strict JSON {"actions":[{"revision":CURRENT_REVISION,"path":[],"expr":EXPR},...]}. '
                           'All actions in a response form ONE atomic batch against the initial/current revision above. '
                           'path is an array of expression-field strings, e.g ["left"], ["then"], or [] for full replacement. '
                           'Every action uses the SAME current revision. Actions execute in listed order; check the final tree. '
                           'You may replace existing subexpressions, introduce holes and fill them, revise earlier choices, or submit the whole tree at []. '
                           'Do not edit requirement/signature/test state. Use ordinary checked patch escape for legal unoffered constructs.')
            result.append({"id": task["id"] + "/" + arm, "task": task["id"], "study": "construction",
                           "arm": arm, "prompt": shared + "\n" + framing})
    return result


def reference(task_id):
    """Harness-only successful witnesses, never included in model prompts/frontier."""
    e = _engine()
    x, zero = e.var(), e.lit(0)
    if task_id == "clamp":
        return {"op": "if", "cond": e.binary("lt", x, zero), "then": zero,
                "else": {"op": "if", "cond": e.binary("lt", e.lit(9), x), "then": e.lit(9), "else": x}}
    if task_id == "digit":
        return {"op": "parse_digit", "value": x}
    if task_id == "callback":
        return {"op": "map", "xs": {"op": "filter", "xs": x,
                "body": {"op": "if", "cond": e.binary("lt", e.var("it"), zero), "then": e.lit(False), "else": e.lit(True)}},
                "body": e.binary("mul", e.var("it"), e.lit(2))}
    if task_id == "cleanup":
        return {"op": "release", "value": {"op": "abs", "value": {"op": "read"}}}
    if task_id == "branch":
        return {"op": "let", "value": {"op": "read"}, "body": {"op": "release", "value":
                {"op": "if", "cond": e.binary("lt", e.var("v"), zero), "then": e.lit(1), "else":
                {"op": "if", "cond": e.binary("eq", e.var("v"), zero), "then": zero, "else": e.lit(2)}}}}
    if task_id == "adjust":
        return e.binary("add", e.binary("mul", x, e.lit(2)), e.lit(1))
    raise ValueError("unknown task")


def wrong_reference(task_id):
    e = _engine()
    if task_id == "callback":
        return {"op": "map", "xs": e.var(), "body": e.binary("mul", e.var("it"), e.lit(2))}
    if task_id in ("cleanup", "branch"):
        return {"op": "release", "value": e.binary("add", {"op": "read"}, e.lit(1))}
    return e.lit(0)


def _edit(task_id, state, expr, path=None):
    return apply(task_id, state, [{"revision": state["revision"], "path": [] if path is None else path, "expr": expr}])


def validate():
    e = _engine()
    sequences = []

    def record(name, passed, **details):
        sequences.append({"id": name, "passed": bool(passed), "details": details})

    for task in tasks():
        task_id = task["id"]
        result = _edit(task_id, start(task), reference(task_id))
        assessed = grade_state(task_id, result["state"])
        record(task_id + "/successful-construction", result["accepted"] and assessed["passed"], grade=assessed)
        result = _edit(task_id, start(task), wrong_reference(task_id))
        assessed = grade_state(task_id, result["state"])
        record(task_id + "/typed-wrong-algorithm", result["accepted"] and not assessed["passed"] and assessed["details"]["checked"], grade=assessed)

    state = start("clamp")
    result = apply("clamp", state, [{"revision": state["revision"], "path": [], "expr": reference("clamp")},
                                    {"revision": state["revision"], "path": ["then"], "expr": e.lit("bad")}])
    record("atomic-late-failure", not result["accepted"] and result["state"] == state, feedback=result["feedback"])

    fresh = _edit("clamp", state, reference("clamp"))["state"]
    result = apply("clamp", fresh, [{"revision": state["revision"], "path": [], "expr": e.lit(0)}])
    record("exact-stale-revision", not result["accepted"] and result["state"] == fresh, feedback=result["feedback"])

    working = start("adjust")
    result = _edit("adjust", working, e.binary("add", e.hole(), e.lit(1)))
    partial = result["state"]
    record("partial-keeps-checked-closure", result["accepted"] and partial["analysis"]["status"] == "incomplete" and
           partial["checked"] == working["checked"] and partial["revision"] != partial["checked"]["revision"], feedback=result["feedback"])

    consumed = e.binary("add", {"op": "release", "value": {"op": "read"}}, e.hole())
    result = _edit("cleanup", start("cleanup"), consumed)
    fact = result["state"]["analysis"]["holes"][0]
    record("resource-shared-across-sibling-holes", result["accepted"] and fact["resource"] == "closed", fact=fact)

    double = e.binary("add", {"op": "release", "value": {"op": "read"}}, {"op": "release", "value": e.lit(0)})
    result = _edit("cleanup", start("cleanup"), double)
    record("reject-double-consumption", not result["accepted"], feedback=result["feedback"])

    uneven = {"op": "if", "cond": e.binary("lt", e.var(), e.lit(0)), "then": reference("cleanup"), "else": {"op": "read"}}
    result = _edit("cleanup", start("cleanup"), uneven)
    record("reject-uneven-branch-join", not result["accepted"], feedback=result["feedback"])

    result = grade_state("clamp", start("clamp"))
    record("holes-never-pass-or-run", not result["passed"] and result["details"]["tests_run"] == 0, grade=result)

    good = _edit("clamp", start("clamp"), reference("clamp"))["state"]
    receipt = test_record("clamp", good)
    tested = e.attach_evidence(good, receipt, oracle_version())
    changed = _edit("clamp", tested, e.lit(0))["state"]
    late = e.attach_evidence(changed, receipt, oracle_version())
    record("stale-async-result-and-body-edit", tested["evidence"][0]["state"] == "tested" and
           all(item["state"] == "stale" for item in late["evidence"]), evidence=late["evidence"])

    changed_oracle = e.attach_evidence(good, receipt, "deliberately-new-oracle")
    record("oracle-revision-invalidates-evidence", changed_oracle["evidence"][-1]["state"] == "stale", evidence=changed_oracle["evidence"])

    mistaken = _edit("clamp", start("clamp"), {"op": "if", "cond": e.binary("lt", e.var(), e.lit(0)),
                  "then": e.lit(1), "else": e.hole()})["state"]
    fixed = apply("clamp", mistaken, [{"revision": mistaken["revision"], "path": ["then"], "expr": e.lit(0)},
                {"revision": mistaken["revision"], "path": ["else"], "expr": reference("clamp")["else"]}])
    record("backtrack-and-user-correction", fixed["accepted"] and grade_state("clamp", fixed["state"])["passed"],
           initial_mistake=mistaken["expr"], revised=fixed["state"]["expr"])

    shifted = e.change_signature(tested, "Str")
    rejected = apply("clamp", shifted, [{"revision": good["revision"], "path": [], "expr": reference("clamp")}])
    record("signature-change-supersedes-builder", shifted["analysis"]["status"] == "invalid" and not rejected["accepted"] and
           shifted["evidence"][0]["state"] == "stale", feedback=rejected["feedback"])

    offered = {family for entry in e.frontier(start("callback")) for family in entry["families"]}
    accepted = _edit("callback", start("callback"), reference("callback"))
    record("unoffered-valid-construct-escape", "filter" not in offered and accepted["accepted"] and
           grade_state("callback", accepted["state"])["passed"], offered=sorted(offered), used_unoffered="filter")

    # Mutants are intentionally wrong policies. Their detection is the control result.
    controls = []
    broken_accepts = e.check(double, "Int", "Int", True, broken_resource=True)["status"] == "checked"
    runtime_caught = False
    try:
        e.evaluate(double, 2, True)
    except e.Rejected:
        runtime_caught = True
    controls.append({"id": "broken-ignore-resource-checker", "detected": broken_accepts and runtime_caught,
                     "broken_claimed_checked": broken_accepts, "independent_runtime_rejected": runtime_caught})
    broken_evidence = e.attach_evidence(changed, receipt, oracle_version(), broken=True)
    controls.append({"id": "broken-attach-stale-test", "detected": broken_evidence["evidence"][-1]["state"] == "tested" and
                     broken_evidence["evidence"][-1]["revision"] != changed["revision"]})
    wrong = _edit("clamp", start("clamp"), e.lit(0))["state"]
    wrong_grade = grade_state("clamp", wrong)
    controls.append({"id": "broken-static-means-correct", "detected": wrong["analysis"]["status"] == "checked" and not wrong_grade["passed"]})
    controls.append({"id": "broken-refuse-everything", "detected": all(row["passed"] for row in sequences if row["id"].endswith("successful-construction"))})

    supported = ["hole", "lit", "var", "add", "sub", "mul", "mod", "eq", "lt", "if", "let", "map", "filter", "abs", "parse_digit", "sum", "len", "read", "release"]
    coverage_witnesses = {"filter": reference("callback"), "mod": e.binary("mod", e.var(), e.lit(2)),
                          "let": {"op": "let", "value": e.var(), "body": e.var("v")}}
    unoffered_checks = {name: e.check(ast, "ListInt" if name == "filter" else "Int",
                                   "ListInt" if name == "filter" else "Int")["status"] for name, ast in coverage_witnesses.items()}
    unsupported = _edit("clamp", start("clamp"), {"op": "fold"})
    return {"passed": all(row["passed"] for row in sequences) and all(row["detected"] for row in controls) and not unsupported["accepted"],
            "sequences": sequences, "sequence_count": len(sequences), "controls": controls,
            "coverage": {"supported_operation_count": len(supported), "supported_operations": supported,
                         "unoffered_valid_witnesses": unoffered_checks, "unsupported_construct": "fold",
                         "unsupported_rejected": not unsupported["accepted"],
                         "scope": "operation families, not a completeness theorem or Fire coverage"},
            "model_calls": 0, "live_loop_measurements": "parent runner pending; no model speed inference"}
