#!/usr/bin/env python3
"""[inferred] Propose finite call-context liveness; Lean must check all data.

The scalar scan regions are atomic boundaries. No result here is a proof.
"""
# @ref LLP 0002.003#34-producers — finite proposals carry no authority.
import importlib.util
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[5]
scan_spec = importlib.util.spec_from_file_location("register_scan", ROOT / "showcase/lexer/arm-d/scan_registers.py")
scan = importlib.util.module_from_spec(scan_spec)
scan_spec.loader.exec_module(scan)
words = [int(x, 16) for x in json.loads((ROOT / "validator-dscan/raw/regenerated/shape.json").read_text())["words"]][:4359]


def branch_target(index, word, bits, shift):
    immediate = (word >> shift) & ((1 << bits) - 1)
    if immediate & (1 << (bits - 1)):
        immediate -= 1 << bits
    return index + immediate


def call(index):
    word = words[index]
    return branch_target(index, word, 26, 0) if word & 0xFC000000 == 0x94000000 else None


def direct_home(index):
    word = words[index]
    if word & 0x3B000000 == 0x39000000 and word >> 30 == 3 and (word >> 5) & 31 == 6:
        return ((word >> 10) & 4095) * 8, bool(word & 0x00400000)
    return None


atomic = {1832: (1889, {0, 1, 4, 8, 11, 12, 13, 17, 30, 32}), 3360: (3446, {0, 1, 4, 5, 8, 17, 30, 32})}
inside = {i for start, (stop, _) in atomic.items() for i in range(start + 1, stop)}
candidate = sorted({direct_home(i)[0] for begin, end in [(1832, 1889), (3360, 3446), (1267, 1330)]
                    for i in range(begin, end) if direct_home(i) is not None and not direct_home(i)[1]})
site_homes = {start: {direct_home(i)[0] for begin, end in [(start, stop), (1267, 1330)]
                     for i in range(begin, end) if direct_home(i) is not None and not direct_home(i)[1]}
              for start, (stop, _) in atomic.items()}
mem_key = {offset: 64 + n for n, offset in enumerate(candidate)}
entries = sorted({0} | {destination for i in range(len(words)) if (destination := call(i)) is not None})
functions = {entry: [i for i in range(entry, entries[k + 1] if k + 1 < len(entries) else len(words)) if i not in inside]
             for k, entry in enumerate(entries)}
contexts = [()]
context_entry = {(): 0}
for context in contexts:
    entry = context_entry[context]
    for index in functions[entry]:
        destination = call(index)
        if destination is not None:
            child = context + (index,)
            active = [context_entry[context[:k]] for k in range(len(context) + 1)]
            assert destination not in active, ("recursive call", child, destination)
            contexts.append(child)
            context_entry[child] = destination
nodes = [(context, index) for context in contexts for index in functions[context_entry[context]]]
node_id = {node: n for n, node in enumerate(nodes)}


def mask(keys):
    return sum(1 << key for key in set(keys))


def key(register):
    return 32 if register == "nzcv" else int(register[1:])


all_mem = mask(mem_key.values())
exit_live = mask([0, 1, 2, 6, 18, *range(19, 31)])
rows = []
for context, index in nodes:
    word = words[index]
    form, reads, writes = scan.decode(word)
    use, define = mask(map(key, reads)), mask(map(key, writes))
    home = direct_home(index)
    if home is not None and home[0] in mem_key:
        if home[1]:
            use |= 1 << mem_key[home[0]]
        else:
            define |= 1 << mem_key[home[0]]
    if index in atomic:
        stop, clobbers = atomic[index]
        use = mask([6, 11, 10] if index == 1832 else [6, 5, 7])
        define = mask(clobbers) | mask(mem_key[offset] for offset in site_homes[index])
        successors = [(context, stop)]
    elif call(index) is not None:
        successors = [(context + (index,), call(index))]
    elif form == "b":
        successors = [(context, branch_target(index, word, 26, 0))]
    elif form == "b.cond":
        successors = [(context, index + 1), (context, branch_target(index, word, 19, 5))]
    elif form == "cbz/cbnz":
        successors = [(context, index + 1), (context, branch_target(index, word, 19, 5))]
    elif form == "tbz/tbnz":
        successors = [(context, index + 1), (context, branch_target(index, word, 14, 5))]
    elif form == "br/ret":
        successors = [(context[:-1], context[-1] + 1)] if context else []
    else:
        successors = [(context, index + 1)]
    rows.append({"context": list(context), "index": index, "use": use, "define": define,
                 "next": [node_id[node] for node in successors]})

live = [0] * len(rows)
changed, passes = True, 0
while changed:
    changed, passes = False, passes + 1
    for number in range(len(rows) - 1, -1, -1):
        row = rows[number]
        after = 0
        for successor in row["next"]:
            after |= live[successor]
        if not row["next"]:
            after |= exit_live
        before = row["use"] | (after & ~row["define"])
        if before != live[number]:
            live[number], changed = before, True
    assert passes < 1000
for row, value in zip(rows, live):
    row["live"] = value

output = {"candidate": candidate, "site_homes": {str(k): sorted(v) for k, v in site_homes.items()},
          "contexts": [list(context) for context in contexts],
          "entries": [context_entry[context] for context in contexts], "passes": passes, "rows": rows}
path = ROOT / "validator-dscan/raw/inline-ident/replay-proposal.json"
path.write_text(json.dumps(output, separators=(",", ":")) + "\n")
print(f"Proposed {len(rows)} nodes, {len(contexts)} call contexts, {len(candidate)} private homes in {passes} passes")
for context, index in nodes:
    if index in atomic:
        successor = node_id[(context, atomic[index][0])]
        live_after = live[successor]
        private = [hex(offset) for offset in candidate if live_after & (1 << mem_key[offset])]
        dirty_live = [hex(offset) for offset in site_homes[index] if live_after & (1 << mem_key[offset])]
        gp = [r for r in range(33) if live_after & (1 << r)]
        print(f"Join {atomic[index][0]}, context {context}: GP {gp}, private homes {private}, changed homes live {dirty_live}")
