"""Wrap a diagnostic K listing and independently compare its linked words."""
# @ref LLP 0049.017.011#following-the-outer-call
import json
import re
import struct
import sys
from pathlib import Path
from blake3 import blake3


def check(test, what):
    if not test:
        raise ValueError(what)


def read(name):
    report = json.loads(Path(name).read_bytes())
    check(report["proved"] is False and report["selectable"] is False, "inspection only")
    check(report["root"] == "_elm_settle", "root")
    check(report["source_blake3"] == blake3(Path("../input/trial.lsrk").read_bytes()).hexdigest(),
          "source mismatch")
    terms = Path("../input/terms").read_bytes().split(b"\n", 2)[2]
    check(report["graph_blake3"] == blake3(terms[:-1]).hexdigest(), "source graph mismatch")
    return report, {p["symbol"]: p for p in report["procedures"]}


before, plans = read("plan.json")
check(before["image_blake3"] is None and set(plans) ==
      {"_elm_" + n for n in ("settle", "charge", "revisit", "feed", "refill", "fare")}, "plans")
if len(sys.argv) == 1:
    # File order is separate from graph dependencies.
    with open("program.S", "x") as out:
        print(".text", file=out)
        order = list(plans.items())
        if Path.cwd().name == "x7":
            order.reverse()
        for name, proc in order:
            check(re.fullmatch(r"_elm_[a-z]+", name), name)
            edges = {c["index"]: c for c in proc["calls"]}
            print(".p2align", proc["alignment"].bit_length()-1, file=out)
            print(".globl", name, file=out)
            print(name + ":", file=out)
            for i, word in enumerate(proc["words"]):
                if i in edges:
                    edge = edges[i]
                    check(edge["target"] in plans, "edge")
                    print("bl" if edge["link"] else "b", edge["target"], file=out)
                else:
                    print(".long", hex(word), file=out)
    sys.exit(0)

after, bodies = read("linked.json")
image = Path("joint").read_bytes()
digest = blake3(image).hexdigest()
check(after["image_blake3"] == digest and plans.keys() == bodies.keys(), "image")
text = Path("linked.txt").read_text()
seen = {int(p,16): int(w,16) for p,w in re.findall(r"^([0-9a-f]+):\s+([0-9a-f]{8})\s", text, re.M)}
for name, body in bodies.items():
    pc, offset = body["address"], body["file_offset"]
    check(f"{pc:016x} <{name}>:" in text.splitlines(), name + " start")
    check(body["calls"] == plans[name]["calls"], name + " edges")
    edges = {c["index"]: c for c in body["calls"]}
    words = body["words"]
    check(len(words) == len(plans[name]["words"]), name + " size")
    for i, w in enumerate(words):
        check(w == struct.unpack_from("<I", image, offset + 4*i)[0] == seen[pc+4*i], name)
        if i in edges:
            c = edges[i]
            delta = (w & 0x3ffffff) - ((w >> 25 & 1) << 26)
            check(w >> 26 == (37 if c["link"] else 5) and
                  pc + 4*(i+delta) == bodies[c["target"]]["address"], name + " target")
        else:
            check(w == plans[name]["words"][i], name + " local")
    print(name, hex(pc), offset, len(words), "words", len(edges), "branches checked")

outer = bodies[after["root"]]
with open("ImageData.lean", "x") as data:
    print("import ImageCheck\nimport Outer\nnamespace Native", file=data)
    print("def digest : List Nat :=", list(digest.encode()), file=data)
    print("def body : Outer.Body := ⟨", list(outer["symbol"].encode()), ",",
          outer["address"], ",", outer["file_offset"], ",", outer["words"], "⟩", file=data)
    print("end Native", file=data)
