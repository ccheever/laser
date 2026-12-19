"""Source differences only. Never execute alternative bodies."""
# @ref LLP 0049.017.011#following-the-outer-call
from pathlib import Path
import json
import sys


def once(text, old, new):
    if text.count(old) != 1:
        raise ValueError(old)
    return text.replace(old, new)


def generate():
    source = Path(__file__).with_name("settle.lsrm").read_text()
    swapped = once(once(once(source, "bl revisit", "bl swap"), "bl charge", "bl revisit"),
                   "bl swap", "bl charge")
    cases = [
        ("reverse", once(source, "cbz flag", "cbnz flag"), 5),
        ("retarget", swapped, 6),
        ("spill", once(source, "str result,[sp,#32]", "str result,[sp,#40]"), 2),
        ("price", once(source, "ldr price,[sp,#24]", "ldr price,[sp,#20]"), 10),
        ("high", once(source, "ldr live,[sp,#16]", "ldr live,[sp,#20]"), 9),
        ("shift", once(source, "lsl #32", "lsl #31"), 12),
        ("width", once(source, "mov w7,w5", "mov x7,x5").replace("cbz flag", "cbz x7"), 3),
        ("pop", once(source, "[sp],#48", "[sp],#32"), 14),
    ]
    for name, text, pos in cases:
        Path(name + ".lsrm").write_text(text)
        print(name, pos)


def verify():
    # Re-evaluate each alternative as a declaration at the same addresses.
    # Absolute displacements are reconstructed independently from the symbols.
    image = json.loads(Path("linked.json").read_text())
    linked = {p["symbol"]: p for p in image["procedures"]}
    original = linked[image["root"]]
    print("import Final\nnamespace Native")
    for line in Path("cases").read_text().splitlines():
        name, pos = line.split()
        changed = json.loads(Path(name + ".json").read_text())
        outer, = [p for p in changed["procedures"] if p["symbol"] == image["root"]]
        words = outer["words"]
        for branch in outer["calls"]:
            i = branch["index"]
            addr = linked[branch["target"]]["address"]
            delta = (addr-original["address"]) // 4 - i
            if not branch["link"] or not -(2**25) <= delta < 2**25:
                raise ValueError(branch)
            words[i] = (37 << 26) + delta % (2**26)
        diffs = [i for i, (x,y) in enumerate(zip(words, original["words"])) if x != y]
        if not diffs or diffs[0] != int(pos) or len(words) != len(original["words"]):
            raise ValueError((name, diffs))
        print(f"theorem wrong_{name} : conforms {{body with words := {words}}} = false := by decide +kernel")
        print("#print axioms wrong_" + name)
    print("end Native")


if len(sys.argv) == 1:
    generate()
else:
    verify()
