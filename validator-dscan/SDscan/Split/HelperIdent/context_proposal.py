#!/usr/bin/env python3
"""[inferred] Untrusted liveness proposal with two explicit scalar macros.
Every edge, use, definition and macro interface needs a Lean proof/check.
@ref LLP 0002.003#34-producers — propose, then independently verify.
"""
import json
from collections import deque
from pathlib import Path

HERE = Path(__file__).resolve().parent
GATE = 2127
HOMES = [2224, 2272, 2280, 2288, 2808]
COUNT = 4359


def main():
    effects = json.loads((HERE / "effects-proposal.json").read_text())
    nexts, uses, defs, loads, stores = [], [], [], [], []
    for index, row in enumerate(effects):
        following = row["next"]
        read, write = {q for q in row["uses"] if q < 34}, {q for q in row["defs"] if q < 34}
        if set(row["defs"]) == set(range(31)) - {6,18} | {32}:
            write = {30}
        load, store = set(), set()
        if row["frame"]:
            frame = row["frame"]
            if frame["offset"] in HOMES:
                (load if frame["load"] else store).add(frame["offset"])
        if row["atCall"]:
            following = [index + 1]
            read, write = {6}, {0, 1, 9, 10, 12, 30, 32}
            load, store = set(HOMES[:3]), set(HOMES[3:])
        if index == GATE:
            following = [2195, 2245]
            read = {6, 9, 10, 11, 12, 13, 14, 15, *range(19, 29)}
            write = {0, 1, 3, 4, 5, 8, 9, 10, 11, 12, 13, 14, 15, 17, 30, 32, *range(19, 29)}
            load, store = set(), set(HOMES)
        nexts.append(following)
        uses.append(read)
        defs.append(write)
        loads.append(load)
        stores.append(store)
    reached = {0}
    pending = deque([0])
    while pending:
        for point in nexts[pending.popleft()]:
            if point not in reached:
                reached.add(point)
                pending.append(point)
    live, homes = [set() for _ in effects], [set() for _ in effects]
    changed = True
    while changed:
        changed = False
        for index in reversed(range(COUNT)):
            if index not in reached:
                continue
            out = set().union(*(live[j] for j in nexts[index]))
            cell = set().union(*(homes[j] for j in nexts[index]))
            if not nexts[index]:
                out |= {0, 1, 2, *range(19, 31)}
            after = uses[index] | (out - defs[index])
            frame = loads[index] | (cell - stores[index])
            if after != live[index] or frame != homes[index]:
                live[index], homes[index] = after, frame
                changed = True
    rows = [{"reachable": i in reached, "live": sorted(live[i]), "homes": sorted(homes[i]),
             "next": nexts[i]} for i in range(COUNT)]
    (HERE / "context-proposal.json").write_text(json.dumps(rows, separators=(",", ":")) + "\n")
    print("Contextual positions", len(reached))
    print("Unexpected macro interiors", sorted(reached.intersection(range(1828, 1894))),
          sorted(reached.intersection(range(1267, 1282))),
          sorted(reached.intersection(range(2128, 2195))),
          sorted(reached.intersection(range(2199, 2247))))
    for stop in [2195, 2245]:
        print("Gate exit", stop, "GP live", sorted(live[stop]), "private homes live", sorted(homes[stop]))
    print("Entry GP", sorted(live[0]), "private homes", sorted(homes[0]))


if __name__ == "__main__":
    main()
