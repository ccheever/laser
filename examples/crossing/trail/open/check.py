"""Check both exported call paths against the same linked file and disassembly."""
# @ref LLP 0049.017.011#checking-the-consumer-once
import json
from pathlib import Path
import re
import struct
import sys
from blake3 import blake3


def check(condition, what):
    if not condition:
        raise ValueError(what)


image = Path("joint").read_bytes()
digest = blake3(image).hexdigest()
print("joint BLAKE3", digest)
assembly = Path("linked.txt").read_text()
decoded = {int(pc, 16): int(op, 16) for pc, op in re.findall(
    r"^([0-9a-f]+):\s+([0-9a-f]{8})\s", assembly, re.M)}
seen = {}


def label(value):
    return bytes(json.loads(value)).decode()


def inspect(tag):
    text = Path(tag + ".lean").read_text()
    [value] = re.findall(r"^def imageBlake3 : List Nat := (.*)$", text, re.M)
    check(label(value) == digest, tag + " image mismatch")
    writer, reader = [json.loads(w) for w in re.findall(
        r"^def words : List Nat := (.*)$", text, re.M)]
    entries = re.findall(
        r"^def (mainEntry|peer0|caller) : (?:Caller|LinkedEntry) := ⟨"
        r"(?:primary, |other0, )?(\[.*?\]), (\d+), (\d+), \d+, (.*)", text, re.M)
    check(sorted(e[0] for e in entries) == ["caller", "mainEntry", "peer0"], tag)
    for kind, symbol, address, offset, rest in entries:
        name = label(symbol)
        pc, start = int(address), int(offset)
        words = writer if kind == "mainEntry" else reader
        if kind == "caller":
            words = json.loads(rest.split("],")[0] + "]")
        check(f"{pc:016x} <{name}>:" in assembly.splitlines(), name + " start")
        check(words == [decoded[pc+4*i] for i in range(len(words))], name + " listing")
        check(struct.pack(f"<{len(words)}I", *words) == image[start:start+4*len(words)],
              name + " bytes")
        entry = (pc, start, words)
        if name in seen:
            check(name == "_elm_fare" and seen[name] == entry, name + " shared")
        seen[name] = entry
        print(tag, name, hex(pc), start, len(words), "words matched disassembly and file")


inspect("elm")
inspect("fir")
check(len(seen) == 5, "expected two callers, two writers and one reader")
for caller, writer in [("_elm_charge", "_elm_feed"), ("_elm_revisit", "_elm_refill")]:
    pc, _, words = seen[caller]
    check(len(words) == 9, caller)
    for index, dest, opcode in [(2, writer, 37), (8, "_elm_fare", 5)]:
        check(words[index] >> 26 == opcode, caller + " branch")
        delta = words[index] & 0x3ffffff
        if delta >= 1 << 25:
            delta -= 1 << 26
        target = pc + 4 * (index + delta)
        check(target == seen[dest][0], dest)
        print(caller, index, "->", dest, hex(target))
a = seen["_elm_charge"][2]
b = seen["_elm_revisit"][2]
diff = [i for i, (x, y) in enumerate(zip(a, b)) if x != y]
check(diff == {"x6": [2, 8], "x7": [2, 5, 8]}[sys.argv[1]], "caller changes")
print("different caller word positions", diff)
