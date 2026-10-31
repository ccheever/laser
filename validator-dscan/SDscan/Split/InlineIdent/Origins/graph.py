#!/usr/bin/env python3
"""[inferred] Propose a finite call-context graph for scalar prefix analysis.

This is producer data, not a reachability or numeric-bound theorem.
"""
# @ref LLP 0002.003#34-producers — keep proposal regeneration inside this row's directory.
import json
import runpy
from pathlib import Path

ROOT = Path(__file__).resolve().parents[5]
proposal = runpy.run_path(str(Path(__file__).resolve().parents[1] / "Replay/propose.py"))
words = proposal["words"]
scan = proposal["scan"]
call = proposal["call"]
branch_target = proposal["branch_target"]
entries = proposal["entries"]
functions = {entry: list(range(entry, entries[k + 1] if k + 1 < len(entries) else len(words)))
             for k, entry in enumerate(entries)}
contexts = [()]
context_entry = {(): 0}
for context in contexts:
    for index in functions[context_entry[context]]:
        destination = call(index)
        if destination is not None:
            child = context + (index,)
            active = [context_entry[context[:k]] for k in range(len(context) + 1)]
            assert destination not in active
            contexts.append(child)
            context_entry[child] = destination
nodes = [(context, index) for context in contexts for index in functions[context_entry[context]]]
number = {node: i for i, node in enumerate(nodes)}
rows = []
for context, index in nodes:
    word = words[index]
    form, _, _ = scan.decode(word)
    if call(index) is not None:
        successors = [(context + (index,), call(index))]
    elif form == "b":
        successors = [(context, branch_target(index, word, 26, 0))]
    elif form in ("b.cond", "cbz/cbnz"):
        successors = [(context, index + 1), (context, branch_target(index, word, 19, 5))]
    elif form == "tbz/tbnz":
        successors = [(context, index + 1), (context, branch_target(index, word, 14, 5))]
    elif form == "br/ret":
        successors = [(context[:-1], context[-1] + 1)] if context else []
    else:
        successors = [(context, index + 1)]
    rows.append({"context": list(context), "index": index, "next": [number[node] for node in successors]})

# [inferred] Preserve the short-input branch until both boolean tests finish.
# Each duplicate has the same actual instruction coordinate and actual edges.
first = number[((113,), 1114)]
second = number[((113,), 1124)]
short_first, short_second = len(rows), len(rows) + 1
rows.append({**rows[first], "next": [rows[first]["next"][0], short_second]})
rows.append({**rows[second]})
rows[number[((113,), 1105)]]["next"][1] = short_first

output = ROOT / "validator-dscan/raw/inline-ident/origin-graph.json"
output.write_text(json.dumps(rows, separators=(",", ":")) + "\n")
print(f"Proposed {len(rows)} origin graph nodes in {len(contexts)} call contexts")
