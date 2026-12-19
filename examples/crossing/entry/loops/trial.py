"""LLP 0049.017.012.002. Development replay for selected entries and their composition."""
import json
import os
from pathlib import Path
import subprocess as sp
from string import Template
import tempfile
from time import perf_counter

from blake3 import blake3

here = Path(__file__).resolve().parent
root = here.parents[3]
os.chdir(root)
target = Path(os.environ.get("CARGO_TARGET_DIR", "target")).resolve() / "debug"
compiler = os.environ.get("LASER_ENTRY_COMPILER", str(target / "laser"))
out = Path(tempfile.mkdtemp(prefix="entry-loops."))
os.environ["OUT_DIR"] = str(out)
os.environ["ELAN_TOOLCHAIN"] = (root / "lean/LaserCheck/lean-toolchain").read_text().strip()
print(out, flush=True)
entries = {
    "direct": ("integrate", "integrate", "top_"),
    "rotated": ("integrate", "rotated", "laser_"),
    "score": ("score", "score", "laser_"),
    "reload": ("reload", "reload", "laser_"),
    "choose": ("score", "choose", "choose_"),
    "total": ("score", "total", "total_"),
    "weight": ("score", "weight", "weight_"),
    "match_key": ("match_key", "match_key", "laser_"),
    "two": ("score", "two", "two_"),
    "pairs": ("score", "pairs", "pairs_"),
    "split": ("score", "split", "split_"),
    "four": ("score", "four", "four_"),
    "batch": ("score", "batch", "batch_"),
    "lanes": ("score", "lanes", "lanes_"),
    "turn": ("integrate", "turn", "turn_"),
    "stride": ("integrate", "stride", "stride_"),
    "changes": ("changes", "changes", "laser_"),
    "filters": ("filters", "filters", "laser_"),
    "hold": ("hold", "hold", "laser_"),
    "signal": ("signal", "signal", "laser_"),
    "vector": ("score", "vector", "vector_"),
    "eight": ("score", "eight", "eight_"),
    "duo": ("score", "duo", "duo_"),
    "ramp": ("score", "ramp", "ramp_"),
    "peeled": ("score", "peeled", "peeled_"),
    "dispatch": ("score", "dispatch", "dispatch_"),
    "alternate": ("integrate", "alternate", "alternate_"),
    "tones": ("tones", "tones", "laser_"),
    "stair": ("score", "stair", "stair_"),
}
tuned = os.environ.get("LASER_ENTRY_RANGES") == "tuned"
ranges = tuned or os.environ.get("LASER_ENTRY_RANGES") == "1"
if ranges:
    entries = {key: entries[key] for key in ("direct", "score", "stride", "dispatch", "stair")}
    entries.update({key: ("traverse", key, key + "_")
                    for key in ("traverse", "exchange", "pipeline", "cascade")})
    entries["calibrate"] = ("calibrate", "calibrate", "calibrate_")
    if tuned:
        entries["tuned"] = ("calibrate", "tuned", "tuned_")
edits = os.environ.get("LASER_ENTRY_RANGES") == "edits"
grants = {}
if edits:
    entries = {key: ("calibrate", key, key + "_")
               for key in ("calibrate", "tuned", "queued", "packed", "stream", "quarter")}
    grants = {name: 2 for name in ("queued", "packed", "stream", "quarter")}
image = out / "client"


def digest(path):
    return blake3(path.read_bytes()).hexdigest()


def select(name, linked=False, wrong=False, *, changed=None):
    source, machine, prefix = entries[name]
    if wrong:
        machine = {"stream": "packed", "traverse": "exchange", "cascade": "pipeline", "dispatch": "duo", "alternate": "stride", "choose": "total", "four": "split", "turn": "stride",
                   "batch": "four", "eight": "duo", "rotated": "integrate"}[name]
    label = "wrong-" if wrong else "linked-" if linked else ""
    if changed is not None:
        label = "changed-"
    dest = out / (label + name)
    k = here / (source + ".lsrk")
    code = here / (machine + ".lsrm")
    args = [compiler, "build", k, "--release", "--prove-asm", "--machine-entry",
            code, "--symbol-prefix", prefix, "--emit-abi", dest, "--static-lib",
            dest / "lib.a", "--json"]
    if name in grants:
        args.extend(["--commute-edits", f"cells:{grants[name]}"])
    if linked:
        args.extend(["--require-linked-entries", image if changed is None else changed[0]])
    start = perf_counter()
    result = sp.run(args, capture_output=True, text=True, timeout=90)
    if wrong or changed is not None:
        diagnostic = "differs at word" if wrong else f"differs at word {changed[1]}"
        assert result.returncode and diagnostic in result.stderr and not dest.exists(), result.stderr
        return
    if result.returncode:
        raise ValueError(result.stderr)
    row = json.loads(result.stdout)
    assert row == json.loads((dest / "selection.json").read_text())
    scope = f"commute{grants[name]}_cells_" if name in grants else ""
    assert row["symbol"] == "_" + prefix + scope + source
    assert row["function"] == source + "." + source
    model = "ordered-u32-trace" if source == "match_key" else "counted-u32-trace"
    if source in ("traverse", "calibrate"):
        model = "ranges-u32-trace"
    if name in grants:
        model = "commuting-u32-trace"
        assert row["commute"] == {"view": "cells", "range": grants[name]}
    else:
        assert "commute" not in row
    assert row["model"] == model and row["runtime_binding_verified"] is False
    for key, item in [("source", k), ("machine", code), ("proof", dest / "selection.lean"),
                      ("archive", dest / "lib.a")]:
        assert row[key + "_blake3"] == digest(item)
    if linked:
        link = row["linked"]
        assert link["image_blake3"] == digest(image)
        pos = link["file_offset"]
        data = b"".join(n.to_bytes(4, "little") for n in row["words"])
        assert image.read_bytes()[pos:pos+len(data)] == data
        assert dict(row, linked=None) == before[name]
    print(name, "linked" if linked else "archive", len(row["words"]), round(perf_counter()-start, 3), flush=True)
    return row


def pair(writer, reader="score"):
    # Both source instances are taken from fresh, individually replayed
    # packages. Refuse any disagreement in shared code or selected image.
    common = None
    bodies = []
    for name, namespace in [(writer, "Writer"), (reader, "Reader")]:
        dest = out / ("linked-" + name)
        path = dest / "selection.lean"
        row = after[name]
        assert digest(path) == row["proof_blake3"]
        assert row["linked"]["image_blake3"] == digest(image)
        head, marker, body = path.read_text().partition("def params :")
        assert marker and (common is None or common == head)
        common = head
        body, marker2, _ = body.partition("#print axioms projection")
        assert marker2 and f'def words : List Nat := {row["words"]}\n' in body
        bodies.append(f"namespace {namespace}\n{marker}{body}end {namespace}\n")
    # Independent concrete controls. The all-input composition theorem
    # is shared by every pairing. A zero reading vanishes in Signal,
    # so Score's [1, 0] does not distinguish stale and post-edit data.
    if reader == "signal":
        # [2, 1, 1] integrates to [2, 5, 9]. Level 9 gives -11.
        values = dict(size=3, first=2, rest=1, correct=2**32-11, stale=2**32-23,
                      edited=2**32-4, empty=0, literal=16)
    else:
        values = dict(size=2, first=1, rest=0, correct=6, stale=3,
                      edited=5, empty=2, literal=4)
    handoff = Template((here / "handoff.lean.in").read_text()).substitute(values)
    return common + "".join(bodies) + handoff


def replay(name, text, refusal=None):
    (out / (name + ".lean")).write_text(text)
    start = perf_counter()
    p = sp.run(["lean", "-j2", "-M", "2048", "-DwarningAsError=true", "--stdin"],
               input=text, text=True, capture_output=True, timeout=45)
    if refusal:
        assert p.returncode and all(msg in p.stdout for msg in refusal), p.stdout[:800]
    else:
        assert p.returncode == 0 and p.stdout.strip() == (
            "'Laser.Entry.composed' depends on axioms: [propext, Classical.choice, Quot.sound]"
        ), p.stdout[:1000]
    print(name, round(perf_counter()-start, 3), flush=True)


if not __debug__:
    raise ValueError("run Python with assertions enabled")
objects = ["--cfg", "tuned"] if tuned else []
if not (ranges or edits):
    objects.append(f"-Clink-arg={out / 'scalar.o'}")
    sp.run(["rustc", "--edition", "2024", "-C", "target-cpu=native", "-O",
        "-C", "no-vectorize-loops", "-C", "no-vectorize-slp",
        "--cfg", "scalar", "--crate-type=lib", "--emit=obj", here / "scalar.rs", "-o", out / "scalar.o"], check=True)
before = {name: select(name) for name in entries}
link_order = list(entries)
rotate = int(os.environ.get("LASER_ROTATE_LINK", "0")) % len(link_order)
link_order = link_order[rotate:] + link_order[:rotate]
if os.environ.get("LASER_REVERSE_LINK") == "1":
    link_order.reverse()
rust = ["rustc", "--edition", "2024", "-C", "target-cpu=native", "-O",
        "-L", f"dependency={target}/deps",
        "--extern", f"laser_ir={target}/liblaser_ir.rlib",
        "--extern", f"laser_pilot={target}/liblaser_pilot.rlib"]
if tuned:
    # Same Rust source and optimizer, separate compilation so both
    # status branches survive. Do not enable cross-object LTO.
    control = out / "control.o"
    sp.run([*rust, here / "sequences.rs", "--cfg", "external_control", "-A", "dead_code",
            "--crate-type=lib", "--emit=obj", "-o", control], check=True)
    objects.append(f"-Clink-arg={control}")
links = [out / name / "lib.a" for name in link_order]
client = "sequences.rs" if ranges else "client.rs"
if edits:
    client = "edits.rs"
    control = out / "edits.o"
    sp.run([*rust, here / client, "--cfg", "external_control", "-A", "dead_code",
            "--crate-type=lib", "--emit=obj", "-o", control], check=True)
    links.insert(int(os.environ.get("LASER_RUST_SLOT", "0")), control)
sp.run([*rust, here / client, *objects, *[f"-Clink-arg={obj}" for obj in links],
        "-o", image], check=True)
after = {name: select(name, True) for name in entries}
if edits:
    select("stream", True, True)
    row = after["packed"]
    store = row["words"].index(0xad0008c1)  # stp q1,q2,[x6]
    pos = row["linked"]["file_offset"] + store * 4
    data = bytearray(image.read_bytes())
    data[pos:pos+4] = (0xad0004c2).to_bytes(4, "little")
    altered = out / "different-order"
    altered.write_bytes(data)
    select("packed", True, changed=(altered, store))
    sp.run([image], check=True)
    raise SystemExit(0)
if ranges:
    for name in ("traverse", "cascade"):
        select(name, True, True)
    # Independent comparison of the linked reset. Never execute this copy.
    row = after["traverse"]
    reset = row["words"].index(0x2a0503e4)  # mov w4,w5
    pos = row["linked"]["file_offset"] + reset * 4
    data = bytearray(image.read_bytes())
    data[pos:pos+4] = (0x2a0403e4).to_bytes(4, "little")
    altered = out / "different-reset"
    altered.write_bytes(data)
    select("traverse", True, changed=(altered, reset))
    sp.run([image], check=True)
    raise SystemExit(0)
select("rotated", True, True)
select("choose", True, True)
select("turn", True, True)
select("four", True, True)
select("batch", True, True)
select("eight", True, True)
select("dispatch", True, True)
select("alternate", True, True)
for selected in ["choose", "total", "weight", "two", "pairs", "split", "four", "batch", "lanes",
                 "vector", "eight", "duo", "ramp", "peeled", "dispatch", "stair", "signal"]:
    for writer in ["direct", "rotated", "stride", "turn", "alternate"]:
        replay(writer + "-" + selected, pair(writer, selected))
replay("direct-chain", pair("direct"))
replay("stride-chain", pair("stride"))
replay("turn-chain", pair("turn"))
replay("alternate-chain", pair("alternate"))
text = pair("rotated")
replay("composed", text)
for reader, expected_result in [("choose", 6), ("signal", 2**32-11)]:
    text = pair("rotated", reader)
    for old, new in [(".post", ".stale"), (".post", ".editedAgain"),
                     (".original", ".exhausted"), (".forwarded", ".literal")]:
        expected = "def plan : Wiring := ⟨.post, .original, .forwarded⟩"
        changed = text.replace(expected, expected.replace(old, new), 1)
        # For deliberate mismatches, avoid kernel conversion on two
        # unequal results near 2^32. Still require the legality failure,
        # the concrete discrepancy, and the independently kernel-checked
        # exact outcomes of all four mutations in the positive replay.
        query = f"probe plan = some {expected_result} := by decide +kernel"
        assert query in changed
        message = f"probe plan differs from expected result {expected_result}"
        checked = f"""probe plan = some {expected_result} := by
  run_tac do
    if probe plan != some {expected_result} then throwError "{message}"
  decide +kernel"""
        replay(reader + "-" + new[1:], changed.replace(query, checked, 1),
               ["plan.legal = true\nis false", "error: " + message])
assert before["direct"]["words"][4] == 0xb8635806
assert before["direct"]["words"][7] == 0xb8235805
# Test the decoding decision itself independently of the machine parser.
proof = (out / "direct/selection.lean").read_text()
for word in (0xb8615806, 0xb8634806, 0xb8637806):
    replay(hex(word), proof.replace(str(0xb8635806), str(word), 1), ["decodeAll words = some authored\nis false"])
proof = (out / "duo/selection.lean").read_text()
assert 0xad4018c3 in before["duo"]["words"]
for word in (0xad4014c3, 0xad4098c3, 0xad0018c3):
    # Different destination, displacement or direction.
    replay(hex(word), proof.replace(str(0xad4018c3), str(word), 1),
           ["decodeAll words = some authored\nis false"])
with (out / "measurements.csv").open("w") as f:
    sp.run([image], stdout=f, check=True)
