"""Give each inspector export a separate namespace, keeping the client fixed."""
# @ref LLP 0049.017.011#provider-substitution
import json
from pathlib import Path
import sys

dest = Path(sys.argv[1])


# Both exports must describe the same portable program up to the
# writer's name. Compare the actual definitions before namespacing.
def definitions(tag, writer):
    text = (dest / (tag+".lean")).read_text()
    prefix = "def primary : Definition := ⟨"+str(list(writer.encode()))+", "
    if text.count(prefix) != 1 or text.count("def machineLabels :") != 2:
        raise ValueError("unexpected inspector format")
    body, end, _ = text.split(prefix)[1].partition("def machineLabels :")
    if not end or "def other0 : Definition" not in body:
        raise ValueError("missing writer or reader")
    return body


if definitions("elm", "feed") != definitions("fir", "refill"):
    raise ValueError("different portable definitions")

# A diagnostic-only entry that copies the count instead of the top ID.
wrong = json.loads((dest / "count.json").read_text())["words"]
if not all(type(w) is int and 0 <= w < 2**32 for w in wrong):
    raise ValueError("invalid instruction list")
(dest / "Count.lean").write_text(f"def countWords : List Nat := {wrong}\n")

shared = """ArmBlock Frame Names Effects Nested ArmEdit Path Trace Wide Delivery Rank
Relate Distance ReadStep Calls Legs Carry""".split()
proof = """FareSource Fare FeedSource FeedEntry FeedRelation FeedResult FeedMachine
Feed Receipt Transfer Trail TransferTests ClientTests""".split()
calls = "Ground Again BridgeCalls Forward Through Reject Client Twice".split()
sources = {
    "Image": None,
    **{m: Path("../entry", m+".lean") for m in shared},
    "Facts": Path("elm/Facts.lean"),
    **{m: Path("proof", m+".lean") for m in proof},
    "Transport": Path("charge/Transport.lean"),
    "Request": Path("charge/routes/reg.lean"),
    **{m: Path("charge", m+".lean") for m in calls},
}
for tag in ("Elm", "Fir"):
    for name, path in sources.items():
        if name == "Image":
            path = dest / (tag.lower()+".lean")
        if name == "FeedMachine" and tag == "Fir":
            path = Path("switch/Cached.lean")
        text = path.read_text()
        if name == "Facts" and tag == "Fir":
            if text.count('def writer := linked "feed"') != 1:
                raise ValueError("writer binding changed")
            text = text.replace('def writer := linked "feed"', 'def writer := linked "refill"')
        lines = text.splitlines(keepends=True)
        start = 0
        for i, line in enumerate(lines):
            if line.startswith("import "):
                if line[7:].strip() not in sources:
                    raise ValueError(line)
                lines[i] = "import "+tag+line[7:]
                start = i+1
        lines.insert(start, "namespace "+tag+"\n")
        (dest / (tag+name+".lean")).write_text("".join(lines)+"\nend "+tag+"\n")
(dest / "order").write_text(" ".join(sources)+"\n")
