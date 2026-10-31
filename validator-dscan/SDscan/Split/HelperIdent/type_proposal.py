#!/usr/bin/env python3
"""[inferred] Propose descriptor/return types from the existing disassembly.

No output is proof. A Lean checker must rederive every instruction transfer,
edge and store requirement from the pinned source instructions.
@ref LLP 0002.003#34-producers — untrusted finite dataflow proposal.
"""
import json
import re
from collections import deque
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
SOURCE = ROOT / "showcase/lexer/arm-d/experiments/raw/dscan/shape.dis"
COUNT = 4359
UNKNOWN, SOURCE_BASE, LENGTH, CAPACITY = range(4)


def reg(text):
    found = re.fullmatch(r"[wx](\d+)", text)
    return int(found[1]) if found and int(found[1]) < 31 else None


def main():
    code = {}
    for line in SOURCE.read_text().splitlines():
        found = re.match(r"\s*([0-9a-f]+):\s*(\S+)\s*(.*)", line)
        if found and int(found[1], 16) // 4 < COUNT:
            code[int(found[1], 16) // 4] = (found[2], found[3])
    assert len(code) == COUNT
    slots = {}
    for offset in [1088, 2272, 6432, 8424, 11048, 13192, 15264, 18376, 19616]:
        slots[offset] = SOURCE_BASE
        slots[offset + 8] = CAPACITY
    slots[18944] = LENGTH
    links = []
    for index, (op, args) in code.items():
        found = re.fullmatch(r"x30, \[x6, #0x([0-9a-f]+)\]", args)
        if op == "str" and found:
            links.append((0 if index == 6 else index, int(found[1], 16)))
    entries = sorted(entry for entry, _ in links)
    assert len(entries) == len(set(entries)) == 18
    owner = {i: max(entry for entry in entries if entry <= i) for i in range(COUNT)}
    tags = {entry: 100 + j for j, entry in enumerate(entries)}
    for entry, offset in links:
        assert offset not in slots
        slots[offset] = tags[entry]
    returns = {entry: [] for entry in entries}
    for index, (op, args) in code.items():
        if op == "bl":
            target = int(args.split()[0], 16) // 4
            assert target in returns, (index, target)
            returns[target].append(index + 1)

    def nexts(index):
        op, args = code[index]
        if op in {"b", "bl"}:
            return [int(args.split()[0], 16) // 4]
        if op.startswith("b.") or op in {"cbz", "cbnz", "tbz", "tbnz"}:
            return sorted(set([index + 1, int(args.split(",")[-1].strip(), 16) // 4]))
        if op == "ret":
            return returns[owner[index]]
        return [index + 1] if index + 1 < COUNT else []

    def transfer(index, before):
        after = list(before)
        op, args = code[index]
        parts = [part.strip() for part in args.split(",")]
        if op == "bl":
            after[30] = tags[int(args.split()[0], 16) // 4]
            return tuple(after)
        if op in {"ret", "str", "strb", "strh", "stp", "cmp", "cmn", "tst", "b"} or op.startswith("b.") or op in {"cbz", "cbnz", "tbz", "tbnz"}:
            return tuple(after)
        dst = reg(parts[0]) if parts else None
        if dst is None:
            return tuple(after)
        after[dst] = UNKNOWN
        if op == "mov" and len(parts) == 2 and parts[0].startswith("x"):
            src = reg(parts[1])
            if src is not None and parts[1].startswith("x"):
                after[dst] = before[src]
        if op == "add" and len(parts) == 3 and parts[0].startswith("x"):
            src = reg(parts[1])
            if src is not None and parts[2] in {"#0x40", "#64"} and before[src] == LENGTH:
                after[dst] = CAPACITY
        found = re.fullmatch(r"x(\d+), \[x6, #0x([0-9a-f]+)\]", args)
        if op == "ldr" and found:
            after[dst] = slots.get(int(found[2], 16), UNKNOWN)
        return tuple(after)

    initial = [UNKNOWN] * 31
    initial[0], initial[1], initial[30] = SOURCE_BASE, LENGTH, tags[0]
    reached = [None] * COUNT
    reached[0] = tuple(initial)
    queue = deque([0])
    while queue:
        index = queue.popleft()
        after = transfer(index, reached[index])
        for dest in nexts(index):
            assert 0 <= dest < COUNT, (index, dest)
            old = reached[dest]
            joined = after if old is None else tuple(a if a == b else UNKNOWN for a, b in zip(old, after))
            if joined != old:
                reached[dest] = joined
                queue.append(dest)
    failures = []
    for index, before in enumerate(reached):
        if before is None:
            continue
        op, args = code[index]
        found = re.fullmatch(r"x(\d+), \[x6, #0x([0-9a-f]+)\]", args)
        if op == "str" and found:
            src, offset = int(found[1]), int(found[2], 16)
            if offset in slots and before[src] != slots[offset]:
                failures.append((index, op, args, before[src], slots[offset]))
        if op == "ret" and before[30] != tags[owner[index]]:
            failures.append((index, op, args, before[30], tags[owner[index]]))
    output = {"slots": sorted(slots.items()), "entries": entries,
              "returns": [returns[e] for e in entries],
              "rows": [{"live": [[r, t] for r, t in enumerate(before or []) if t],
                        "next": nexts(i), "reachable": before is not None}
                       for i, before in enumerate(reached)]}
    (HERE / "type-proposal.json").write_text(json.dumps(output, separators=(",", ":")) + "\n")
    print("entries", entries)
    print("reachable", sum(row is not None for row in reached), "typed slots", len(slots))
    print("store/return failures", failures)


if __name__ == "__main__":
    main()
