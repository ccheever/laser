"""Safe bounded surrogate, fixed pilot prompts, and strict response grading."""

import ast
import copy
import hashlib
import json
from pathlib import Path


def _operators():
    return {ast.Add: "+", ast.Sub: "-", ast.Mult: "*", ast.Mod: "%",
            ast.Eq: "==", ast.NotEq: "!=", ast.Lt: "<", ast.LtE: "<=",
            ast.Gt: ">", ast.GtE: ">="}


def parse(source):
    """Parse only the documented subset into a tagged tree; never execute Python."""
    def convert(node):
        if isinstance(node, ast.Module):
            return ["block", *[convert(x) for x in node.body]]
        if isinstance(node, ast.Constant) and type(node.value) in (int, str, bool):
            return ["literal", node.value]
        if isinstance(node, ast.Name):
            return ["name", node.id]
        if isinstance(node, ast.List):
            return ["list", *[convert(x) for x in node.elts]]
        if isinstance(node, ast.Subscript):
            return ["index", convert(node.value), convert(node.slice)]
        if isinstance(node, ast.Assign) and len(node.targets) == 1:
            return ["set", convert(node.targets[0]), convert(node.value)]
        if isinstance(node, ast.Expr):
            return ["do", convert(node.value)]
        if isinstance(node, ast.If):
            return ["if", convert(node.test), ["block", *map(convert, node.body)],
                    ["block", *map(convert, node.orelse)]]
        if isinstance(node, ast.For) and isinstance(node.target, ast.Name) and not node.orelse:
            return ["for", node.target.id, convert(node.iter), ["block", *map(convert, node.body)]]
        if isinstance(node, ast.Call) and isinstance(node.func, ast.Name) and not node.keywords:
            if node.func.id not in ("len", "copy_list", "append", "emit", "acquire", "use", "close", "resource_state", "events"):
                raise ValueError("unsupported call")
            return ["call", node.func.id, *map(convert, node.args)]
        if isinstance(node, ast.BinOp) and type(node.op) in _operators():
            return ["binary", _operators()[type(node.op)], convert(node.left), convert(node.right)]
        if isinstance(node, ast.Compare) and len(node.ops) == 1 and type(node.ops[0]) in _operators():
            return ["binary", _operators()[type(node.ops[0])], convert(node.left), convert(node.comparators[0])]
        if isinstance(node, ast.UnaryOp) and isinstance(node.op, ast.USub):
            return ["binary", "-", ["literal", 0], convert(node.operand)]
        raise ValueError("unsupported syntax: " + type(node).__name__)
    return convert(ast.parse(source))


def render(tree):
    def expr(node):
        tag, *args = node
        if tag == "literal":
            return repr(args[0])
        if tag == "name":
            return args[0]
        if tag == "list":
            return "[" + ", ".join(map(expr, args)) + "]"
        if tag == "index":
            return expr(args[0]) + "[" + expr(args[1]) + "]"
        if tag == "binary":
            return "(" + expr(args[1]) + " " + args[0] + " " + expr(args[2]) + ")"
        if tag == "call":
            return args[0] + "(" + ", ".join(map(expr, args[1:])) + ")"
        raise ValueError(tag)
    def block(node, depth):
        lines = []
        for statement in node[1:]:
            tag, *args = statement
            indent = "    " * depth
            if tag == "set":
                lines.append(indent + expr(args[0]) + " = " + expr(args[1]))
            elif tag == "do":
                lines.append(indent + expr(args[0]))
            elif tag == "if":
                lines.append(indent + "if " + expr(args[0]) + ":")
                lines.extend(block(args[1], depth + 1))
                if args[2][1:]:
                    lines.append(indent + "else:")
                    lines.extend(block(args[2], depth + 1))
            elif tag == "for":
                lines.append(indent + "for " + args[0] + " in " + expr(args[1]) + ":")
                lines.extend(block(args[2], depth + 1))
            else:
                raise ValueError(tag)
        return lines
    return "\n".join(block(tree, 0))


def _tags():
    return dict(zip(("block", "literal", "name", "list", "index", "set", "do", "if", "for", "call", "binary"),
                    ("q0", "q1", "q2", "q3", "q4", "q5", "q6", "q7", "q8", "q9", "qa")))


def encode(tree):
    def visit(node):
        if not isinstance(node, list):
            return node
        return [_tags()[node[0]], *[visit(x) for x in node[1:]]]
    return json.dumps(visit(tree), separators=(",", ":"))


def decode(text):
    reverse = {v: k for k, v in _tags().items()}
    def visit(node):
        if not isinstance(node, list):
            return node
        if not node or node[0] not in reverse:
            raise ValueError("unknown tag")
        return [reverse[node[0]], *[visit(x) for x in node[1:]]]
    return visit(json.loads(text))


def execute(tree, inputs, mutant=None):
    """Evaluate own tree with a finite step budget and deterministic fake handles."""
    env = copy.deepcopy(inputs)
    output, handles, log = [], {}, []
    budget = [10000]
    def tick():
        budget[0] -= 1
        if budget[0] < 0:
            raise ValueError("step budget exceeded")
    def call(name, args):
        if name == "emit":
            output.append(copy.deepcopy(args[0]))
        elif name == "len":
            return len(args[0])
        elif name == "copy_list":
            return list(args[0])
        elif name == "append":
            args[0].append(args[1])
        elif name == "acquire":
            label = args[0]
            if label in handles:
                raise ValueError("reacquire unsupported")
            handles[label] = True
            log.append("open:" + label)
            return label
        elif name == "use":
            label = args[0]
            allowed = handles.get(label, False)
            log.append(("use:" if allowed else "denied:") + label)
            return allowed
        elif name == "close":
            label = args[0]
            allowed = handles.get(label, False)
            log.append(("close:" if allowed else "double-close:") + label)
            if mutant != "ignore_close":
                handles[label] = False
            return allowed
        elif name == "resource_state":
            return [[name, handles[name]] for name in sorted(handles)]
        elif name == "events":
            return list(log)
        else:
            raise ValueError("unknown API")
        return None
    def expr(node):
        tick()
        tag, *args = node
        if tag == "literal":
            return args[0]
        if tag == "name":
            return env[args[0]]
        if tag == "list":
            return [expr(x) for x in args]
        if tag == "index":
            return expr(args[0])[expr(args[1])]
        if tag == "call":
            return call(args[0], [expr(x) for x in args[1:]])
        if tag == "binary":
            op, left, right = args[0], expr(args[1]), expr(args[2])
            if op == "==" and mutant == "invert_equality":
                return left != right
            operations = {"+": lambda: left + right, "-": lambda: left - right,
                          "*": lambda: left * right, "%": lambda: left % right,
                          "==": lambda: left == right, "!=": lambda: left != right,
                          "<": lambda: left < right, "<=": lambda: left <= right,
                          ">": lambda: left > right, ">=": lambda: left >= right}
            return operations[op]()
        raise ValueError("unknown expression")
    def run(block):
        for node in block[1:]:
            tick()
            tag, *args = node
            if tag == "set":
                value = expr(args[1])
                if mutant == "copy_bindings":
                    value = copy.deepcopy(value)
                if args[0][0] == "name":
                    env[args[0][1]] = value
                elif args[0][0] == "index":
                    expr(args[0][1])[expr(args[0][2])] = value
                else:
                    raise ValueError("invalid target")
            elif tag == "do":
                expr(args[0])
            elif tag == "if":
                run(args[1] if expr(args[0]) else args[2])
            elif tag == "for":
                values = list(expr(args[1]))
                if mutant == "reverse_loops":
                    values.reverse()
                for value in values:
                    env[args[0]] = value
                    run(args[2])
            else:
                raise ValueError("unknown statement")
    run(tree)
    return {"out": output}


def _tasks():
    return [
        {"id": "revision", "input": {"rev": 3, "value": 10, "updates": [[3, 4], [3, 90], [5, 7], [4, -2], [5, 8]]},
         "source": """accepted = []
for event in updates:
    if event[0] == rev:
        value = value + event[1]
        rev = rev + 1
        append(accepted, value)
emit([rev, value, accepted])""",
         "expected": {"out": [[6, 20, [14, 12, 20]]] }},
        {"id": "decoder", "input": {"bytes": [2, 5, 0, 7, -1, 3, 4, 0, 0, 9]},
         "source": """pending = []
frames = []
bad = 0
for byte in bytes:
    if byte < 0:
        pending = []
        bad = bad + 1
    else:
        if byte == 0:
            append(frames, copy_list(pending))
            pending = []
        else:
            append(pending, byte)
emit([frames, pending, bad])""",
         "expected": {"out": [[[[2, 5], [3, 4], []], [9], 1]]}},
        {"id": "alias", "input": {"items": [2, 4, 1]},
         "source": """shared = items
saved = copy_list(items)
for number in saved:
    if number % 2 == 0:
        append(shared, number + 1)
    else:
        shared[0] = shared[0] + number
emit([items, saved, shared])""",
         "expected": {"out": [[[3, 4, 1, 3, 5], [2, 4, 1], [3, 4, 1, 3, 5]]]}},
        {"id": "lifecycle", "input": {"attempts": [1, 0, 1]},
         "source": """handle = acquire('reader')
alias = handle
answers = []
for attempt in attempts:
    if attempt == 0:
        close(alias)
    else:
        append(answers, use(handle))
close(handle)
emit([answers, resource_state(), events()])""",
         "expected": {"out": [[[True, False], [["reader", False]], ["open:reader", "use:reader", "close:reader", "denied:reader", "double-close:reader"]]]}},
        {"id": "nested", "input": {"rows": [[3, 2], [1, 4, 2], [5]]},
         "source": """carry = 1
totals = []
for row in rows:
    subtotal = 0
    for number in row:
        if (number + carry) % 2 == 0:
            subtotal = subtotal + number * carry
        else:
            carry = carry + 1
    append(totals, subtotal)
emit([carry, totals])""",
         "expected": {"out": [[5, [3, 8, 0]]]}},
        {"id": "callbacks", "input": {"generation": 2, "queued": [[2, 5], [2, 8], [3, -1], [3, 4], [4, 7]]},
         "source": """value = 0
seen = []
for callback in queued:
    if callback[0] == generation:
        if callback[1] < 0:
            generation = generation + 1
        else:
            value = value + callback[1]
            append(seen, value)
            if value > 10:
                generation = generation + 1
emit([generation, value, seen])""",
         "expected": {"out": [[5, 20, [5, 13, 20]]] }},
        {"id": "construct", "input": {}, "kind": "choice",
         "requirement": "Select the body that acquires one 'job' handle, uses it exactly once iff ready is true, then closes it exactly once on both ready=true and ready=false. No use may occur after close. Grade covers BOTH boolean inputs. A body must end with emit([resource_state(), events()]).",
         "candidates": {
             "A": "h = acquire('job')\nif ready:\n    use(h)\n    close(h)\nemit([resource_state(), events()])",
             "B": "h = acquire('job')\nclose(h)\nif ready:\n    use(h)\nemit([resource_state(), events()])",
             "C": "h = acquire('job')\nif ready:\n    use(h)\nclose(h)\nemit([resource_state(), events()])",
             "D": "h = acquire('job')\nuse(h)\nclose(h)\nemit([resource_state(), events()])"},
         "expected": {"choice": "C"}},
        {"id": "repair", "input": {}, "kind": "choice",
         "requirement": "Select the replacement for PATCH. State starts active=true, value=0, history=[]. For events [5,0,7,0,9], positive events add to value/history only while active. Zero cancels permanently; final output must be [false,5,[5]]. Test also [0,3], [2,4], [] and [1,0,2,3]. Preserve the rest of this program.",
         "template": "active = True\nvalue = 0\nhistory = []\nfor event in events_in:\n    PATCH\nemit([active, value, history])",
         "candidates": {
             "A": "if event == 0:\n    active = False\nelse:\n    if active:\n        value = value + event\n        append(history, value)",
             "B": "if event == 0:\n    active = False\nelse:\n    value = value + event\n    append(history, value)",
             "C": "if event == 0:\n    active = True\nelse:\n    if active:\n        value = value + event\n        append(history, value)",
             "D": "if event == 0:\n    active = False\nelse:\n    if active:\n        value = event\n        append(history, value)"},
         "expected": {"choice": "A"}},
    ]


def _examples():
    return [
        {"source": """score = 1
for item in data:
    if item > 2:
        score = score + item
emit(score)""", "input": {"data": [1, 4, 2]}, "expected": {"out": [5]},
         "trace": "score starts 1. item=1: >2 false, score=1. item=4: true, score=5. item=2: false, score=5. emit captures 5."},
        {"source": """token = acquire('demo')
ok = use(token)
close(token)
emit([ok, resource_state()])""", "input": {}, "expected": {"out": [[True, [["demo", False]]]]},
         "trace": "acquire demo: live=true, event open:demo, token='demo'. use demo: ok=true, event use:demo. close demo: live=false, event close:demo. emit captures [true, [['demo', false]]]."},
    ]


def _reference(novel):
    common = """SURROGATE-V1, an experimental tiny language, not Fire. Only this reference defines semantics.
Values: unbounded integers, booleans, strings, lists. 0 and empty lists/strings are false; others use ordinary truthiness. Operators + - * % == != < <= > >= have ordinary integer/comparison meaning; % is nonnegative for the positive divisors here. Expressions/arguments evaluate left to right. Assignment binds a value; lists alias (no implicit copy). Indexing is zero based; assigning x[i] mutates that list. Lists nest and alias. for evaluates its list once and iterates a shallow snapshot of its elements in order. if runs exactly one branch. No implicit concurrency, retries, exceptions, overflow, or hidden cleanup. emit captures a deep copy immediately. All given programs stay within valid index and arithmetic bounds.
APIs (identical in every encoding): len(list); copy_list(list) makes a shallow independent list; append(list,value) mutates in place. acquire(label) creates one live handle identified by that string, logs 'open:LABEL', and returns the label (labels are never reacquired). use(handle) logs 'use:LABEL' and returns true if live, otherwise logs 'denied:LABEL' and returns false. close(handle) returns whether it was live, logs 'close:LABEL' if live else 'double-close:LABEL', and sets live=false. Assigning a handle string creates an alias, not a second handle. resource_state() returns [[label,live],...] sorted by label. events() returns a copied event log. emit(value) appends the value to output; other mutation APIs return no useful value. Each run starts with empty output/resources/log and only its supplied input bindings. The final JSON key out is the complete list of emitted values; final bindings are not added automatically.
"""
    if not novel:
        return common + "Encoding: Python-shaped subset. Indentation defines blocks. Lists use []; True/False are booleans; calls use name(args); # comments are not used. No imports, methods, functions, or any other Python syntax is supported.\n"
    return common + """Encoding: tagged JSON arrays; these represent the EXACT same operations, names and evaluation order. This is unfamiliar notation, not different semantics. Tags:
[q0,stmt,...] block; [q1,value] literal; [q2,name] variable; [q3,expr,...] list expression; [q4,list_expr,index_expr] index; [q5,target,expr] assignment; [q6,expr] expression statement; [q7,condition,then_block,else_block] if; [q8,variable_name,list_expr,body_block] for; [q9,api_name,arg,...] call; [qa,operator,left,right] binary. Every tag/operator/name is a JSON string (shown unquoted here only for readability). Literals true/false are JSON booleans. No tag is an extra API.\n"""


def _display(source, novel):
    tree = parse(source)
    return encode(tree) if novel else render(tree)


def _full_candidate(task, label):
    source = task["candidates"][label]
    if "template" not in task:
        return source
    return task["template"].replace("    PATCH", "\n".join("    " + line for line in source.splitlines()))


def cases():
    result = []
    for task in _tasks():
        for arm in ("baseline", "traces", "unfamiliar", "context_last"):
            novel = arm == "unfamiliar"
            contract = ("Reply ONLY with a JSON object {\"choice\":\"A\"} replacing A with exactly one offered label; no reasoning, fences, or other keys."
                        if task.get("kind") == "choice" else
                        "Predict exact complete output. Reply ONLY with JSON object {\"out\":[...]} and no reasoning, fences, or other keys. Use JSON booleans.")
            context = _reference(novel) + "\nRESPONSE CONTRACT: " + contract
            teaching = "\nTEACHING EXAMPLES (different programs from the task):\n"
            for example in _examples():
                teaching += "Program:\n" + _display(example["source"], novel) + "\nInput: " + json.dumps(example["input"]) + "\nOutput: " + json.dumps(example["expected"]) + "\n"
                if arm == "traces":
                    teaching += "Worked transitions: " + example["trace"] + "\n"
            if task.get("kind") == "choice":
                question = "\nTASK: " + task["requirement"] + "\nComplete candidate bodies (including unchanged context):\n"
                for label in task["candidates"]:
                    question += label + ":\n" + _display(_full_candidate(task, label), novel) + "\n"
            else:
                question = "\nTASK program:\n" + _display(task["source"], novel) + "\nInput: " + json.dumps(task["input"]) + "\nPredict its complete output.\n"
            prompt = (teaching + question + "\nAUTHORITATIVE CONTEXT:\n" + context if arm == "context_last"
                      else context + teaching + question)
            result.append({"id": "semantics/" + task["id"] + "/" + arm,
                           "task": task["id"], "study": "semantics", "arm": arm,
                           "prompt": prompt})
    return result


def _strict_loads(text):
    def pairs(items):
        obj = {}
        for key, value in items:
            if key in obj:
                raise ValueError("duplicate key")
            obj[key] = value
        return obj
    def constant(_):
        raise ValueError("nonfinite number")
    return json.loads(text, object_pairs_hook=pairs, parse_constant=constant)


def grade(case_id, response_text):
    case = next((case for case in cases() if case["id"] == case_id), None)
    if case is None:
        return {"passed": False, "reason": "unknown_case"}
    task = next(task for task in _tasks() if task["id"] == case["task"])
    if not isinstance(response_text, str) or len(response_text) > 20000:
        return {"passed": False, "reason": "response_size_or_type"}
    try:
        actual = _strict_loads(response_text)
    except (ValueError, TypeError, RecursionError) as error:
        return {"passed": False, "reason": "invalid_json", "detail": str(error)}
    expected = task["expected"]
    # JSON serialization distinguishes false/0 and true/1, unlike Python equality.
    passed = type(actual) is dict and json.dumps(actual, sort_keys=True) == json.dumps(expected, sort_keys=True)
    return {"passed": passed, "reason": "correct" if passed else "incorrect_complete_result",
            "expected": expected, "actual": actual}


def _choice_oracle(task):
    accepted = []
    for label in task["candidates"]:
        tree = parse(_full_candidate(task, label))
        if task["id"] == "construct":
            expected = lambda ready: {"out": [[[["job", False]], ["open:job"] + (["use:job"] if ready else []) + ["close:job"]]]}
            passed = all(execute(tree, {"ready": ready}) == expected(ready) for ready in (False, True))
        else:
            # Independent cancellation specification: only the prefix before first zero contributes.
            def expected(sequence):
                prefix = sequence[:sequence.index(0)] if 0 in sequence else sequence
                running, history = 0, []
                for value in prefix:
                    running += value
                    history.append(running)
                return {"out": [[0 not in sequence, running, history]]}
            passed = all(execute(tree, {"events_in": sequence}) == expected(sequence)
                         for sequence in ([5, 0, 7, 0, 9], [0, 3], [2, 4], [], [1, 0, 2, 3]))
        if passed:
            accepted.append(label)
    return accepted


def validate():
    checks, mutants = [], []
    def record(name, passed, **details):
        checks.append({"check": name, "passed": bool(passed), **details})
    for task in _tasks():
        sources = [task["source"]] if "source" in task else [_full_candidate(task, label) for label in task["candidates"]]
        for i, source in enumerate(sources):
            tree = parse(source)
            record(task["id"] + "/roundtrip/" + str(i), parse(render(tree)) == tree and decode(encode(tree)) == tree)
        if "source" in task:
            tree = parse(task["source"])
            actual = execute(tree, task["input"])
            record(task["id"] + "/handwritten_oracle", actual == task["expected"], actual=actual)
            for mutant in ("reverse_loops", "invert_equality", "copy_bindings", "ignore_close"):
                wrong = execute(tree, task["input"], mutant)
                if wrong != actual:
                    mutants.append({"task": task["id"], "mutant": mutant, "output": wrong})
                    record(task["id"] + "/reject_mutant/" + mutant,
                           not grade("semantics/" + task["id"] + "/baseline", json.dumps(wrong))["passed"])
        else:
            accepted = _choice_oracle(task)
            record(task["id"] + "/unique_choice", accepted == [task["expected"]["choice"]], accepted=accepted)
            for label in task["candidates"]:
                record(task["id"] + "/candidate_grade/" + label,
                       grade("semantics/" + task["id"] + "/baseline", json.dumps({"choice": label}))["passed"] == (label in accepted))
    for example in _examples():
        record("teaching/" + str(len(checks)), execute(parse(example["source"]), example["input"]) == example["expected"])
    for case in cases():
        expected = next(t["expected"] for t in _tasks() if t["id"] == case["task"])
        record(case["id"] + "/correct", grade(case["id"], json.dumps(expected))["passed"])
        for wrong in ("{}", "[]", "null", "```json\n" + json.dumps(expected) + "\n```", '{"out":[],"out":[]}', '{"out": [NaN]}', json.dumps({**expected, "extra": 1})):
            record(case["id"] + "/strict_contract", not grade(case["id"], wrong)["passed"])
    for bad in ("import os", "emit(__import__('os'))", "while True:\n    emit(1)", "x = [n for n in data]", "x.append(1)"):
        try:
            parse(bad)
            rejected = False
        except ValueError:
            rejected = True
        record("unsupported_syntax/" + bad, rejected)
    record("mutants/all_classes_killed", {x["mutant"] for x in mutants} == {"reverse_loops", "invert_equality", "copy_bindings", "ignore_close"})
    return {"version": "surrogate-v1", "seed": 6036038040, "cases": len(cases()), "tasks": 8, "arms": 4,
            "passed": all(x["passed"] for x in checks), "checks": checks, "semantic_mutants_killed": mutants,
            "model_trials": "not run by this module"}


def main():
    import sys
    directory = Path(__file__).resolve().parent
    action = sys.argv[1] if len(sys.argv) > 1 else "validate"
    if action == "cases":
        print(json.dumps(cases(), indent=2))
    elif action == "validate":
        report = validate()
        (directory / "validation.json").write_text(json.dumps(report, indent=2) + "\n")
        print(json.dumps({"passed": report["passed"], "checks": len(report["checks"]), "mutants": len(report["semantic_mutants_killed"])}))
        sys.exit(0 if report["passed"] else 1)
    elif action == "freeze":
        (directory / "cases.json").write_text(json.dumps(cases(), indent=2) + "\n")
        files = [directory / name for name in ("README.md", "suite.py", "validation.json", "cases.json")]
        root = directory.parents[2]
        files += [root / "llp" / name for name in ("0006.036-learnable-execution-semantics.rfc.md", "0006.038-generation-ordered-syntax.rfc.md", "0006.040-language-model-codesign.rfc.md")]
        manifest = {"version": "surrogate-v1", "seed": 6036038040,
                    "sha256": {str(path.relative_to(root)): hashlib.sha256(path.read_bytes()).hexdigest() for path in files},
                    "prompt_costs": [{"id": x["id"], "characters": len(x["prompt"]), "whitespace_words": len(x["prompt"].split())} for x in cases()]}
        (directory / "freeze.json").write_text(json.dumps(manifest, indent=2) + "\n")
        print(json.dumps({"cases": len(cases()), "files_hashed": len(files)}))
    else:
        raise ValueError("expected cases, validate, or freeze")


if __name__ == "__main__":
    main()
