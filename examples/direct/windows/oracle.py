"""Generate static cases with python3 -B oracle.py late.lsrm late.bin >cases.txt.

Each row is id, verdict, debit PC, init PC, then hexadecimal Arm64 words.
PCs are zero-based word indices. Never execute the mutated programs.
"""
# @ref LLP 0047.010#what-would-settle-the-first-question — freeze labels before testing either checker.

import hashlib
import itertools
import struct
import sys
from pathlib import Path


DEBIT = "sub x8, x8, #4"
INIT = "ldp w13, w14, [x9, #8]"
FIELDS = {
    "b": (26, 0), "b.eq": (19, 5), "b.ne": (19, 5), "b.hs": (19, 5),
    "cbz": (19, 5), "cbnz": (19, 5), "tbz": (14, 5), "tbnz": (14, 5),
}


def verdict(ops, edges, debit, init):
    """Reachability uses source edges only. A branch may take either outcome."""
    seen = set()
    pending = [(0, False)]
    while pending:
        pc, ready = pending.pop()
        if (pc, ready) in seen:
            continue
        seen.add((pc, ready))
        if pc == debit:
            ready = True
        elif pc == init:
            if not ready:
                return "reject"
            ready = False
        if pc in edges:
            pending.append((edges[pc], ready))
        if ops[pc] not in ("b", "ret"):
            pending.append((pc + 1, ready))
    return "accept"


def encode(word, op, delta):
    width, shift = FIELDS[op]
    mask = (1 << width) - 1
    assert -(1 << (width - 1)) <= delta < (1 << (width - 1))
    return (word & ~(mask << shift)) | ((delta & mask) << shift)


def cases(name, blocks, words=None):
    labels = {}
    lines = []
    for label, block in blocks:
        labels[label] = len(lines)
        lines.extend(block)
    ops = [line.split()[0] for line in lines]
    edges = {i: labels[line.split()[-1]] for i, line in enumerate(lines)
             if ops[i] in FIELDS}
    assert lines.count(DEBIT) == lines.count(INIT) == 1
    debit, init = lines.index(DEBIT), lines.index(INIT)
    if words is None:
        words = [BASE[line] if op not in FIELDS else BASE[op]
                 for line, op in zip(lines, ops)]
        for i, target in edges.items():
            words[i] = encode(words[i], ops[i], target - i)
    assert len(lines) == len(words)
    assert words[debit] == 0xd1001108 and words[init] == 0x2941392d

    def emit(key):
        expected = verdict(ops, edges, debit, init)
        print(key, expected, debit, init, " ".join("%08x" % w for w in words))

    emit(name)
    for i, original in list(edges.items()):
        word = words[i]
        assert encode(word, ops[i], original - i) == word
        for target in range(len(lines)):
            if target != original:
                edges[i] = target
                words[i] = encode(word, ops[i], target - i)
                emit(f"{name}_{i}_{target}")
        edges[i], words[i] = original, word


def frozen(path, digest):
    data = Path(path).read_bytes()
    if hashlib.sha256(data).hexdigest() != digest:
        raise ValueError(f"unexpected solver fixture {path}")
    return data


def solver(source, binary):
    raw = frozen(source, "9ab642944643e10a35554d07aa78323d4956cbf05294ad4cc252a614833ff95f")
    code = frozen(binary, "cf7080a3a5c84718757c5dce459ec4860611e46e8c07c15859efe7efa50f677c")
    blocks = []
    for line in raw.decode().splitlines():
        if line.startswith("  ") and line.endswith(":"):
            blocks.append((line.strip()[:-1], []))
        elif line.startswith("    "):
            blocks[-1][1].append(line.strip())
    cases("solver", blocks, list(struct.unpack("<141I", code)))


BASE = {
    DEBIT: 0xd1001108, INIT: 0x2941392d, "ret": 0xd65f03c0,
    "movi v0.16b, #0": 0x4f00e400, "movi v1.16b, #0": 0x4f00e401,
    "mov x10, #0": 0xd280000a,
    "b": 0x14000000, "tbz": 0x36000007, "cbnz": 0xb500000e,
}


def diamonds(loop):
    # Stub and explicit jumps preserve the two arms under every layout.
    back = ["cbnz x14, fork"] if loop else []
    blocks = [
        ("fork", [DEBIT, "tbz w7, #0, cold", "b hot"]),
        ("hot", ["movi v0.16b, #0", "b join"]),
        ("cold", ["movi v1.16b, #0", "b join"]),
        ("join", ["mov x10, #0", INIT] + back + ["b exit"]),
        ("exit", ["ret"]),
    ]
    for n, order in enumerate(itertools.permutations(blocks)):
        cases(f"diamond{loop}_{n}", [("entry", ["b fork"]), *order])


if __name__ == "__main__":
    solver(*sys.argv[1:])
    diamonds(0)
    diamonds(1)
