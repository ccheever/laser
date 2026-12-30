"""Recreate five *classes* of iterator error in isolation, without any consumer code."""
import subprocess as sp
import tempfile
from pathlib import Path
from dispatch import LASER

# @ref LLP 0068.036.003#predeclared-correctness-tests — a wrapper around a word does not refine its payload.
COARSE = """record Value: bits: u64
record Slot: bits: u64
record Ref: at: u32
fn number(n: u32) -> Value: return Value(bits: u64(n))
fn flag() -> Value: return Value(bits: 0xffffffff)
fn absent() -> Value: return Value(bits: 0xfffffffe)
fn as_ref(v: Value) -> Ref: return Ref(at: u32(v.bits))
fn read_number(v: Value) -> u64: return v.bits
fn read_slot(s: Slot) -> u64: return s.bits
fn read_ref(r: Ref) -> u64: return u64(r.at)
pub fn demo(low, high: u32) -> u64:
	let value = number(low)
	let slot = Slot(bits: 3)
	return read_number(value) +% read_slot(slot) +% read_ref(as_ref(value))
"""
# Model a site where separate kinds are known at construction.
NARROW = """record Low: bits: u32
record High: bits: u32
record Number: bits: u32
record Flag: bits: u32
record Absent: tag: u32
record Slot: bits: u64
record Ref: at: u32
fn number(n: Low) -> Number: return Number(bits: n.bits)
fn flag() -> Flag: return Flag(bits: 1)
fn absent() -> Absent: return Absent(tag: 0)
fn as_ref(v: Number) -> Ref: return Ref(at: v.bits)
fn read_number(v: Number) -> u64: return u64(v.bits)
fn read_slot(s: Slot) -> u64: return s.bits
fn read_ref(r: Ref) -> u64: return u64(r.at)
pub fn demo(lo, hi: u32) -> u64:
	let low = Low(bits: lo)
	let high = High(bits: hi)
	let value = number(low)
	let slot = Slot(bits: 3)
	return read_number(value) +% read_slot(slot) +% read_ref(as_ref(value))
"""
MISTAKES = [
    ("number(low)", "number(high)"),
    ("read_number(value)", "read_number(flag())"),
    ("read_number(value)", "read_number(slot)"),
    ("read_slot(slot)", "read_slot(value)"),
    ("as_ref(value)", "as_ref(absent())"),
]


def trial(folder, source):
    path = folder / "words.lsr"
    def compiles(text, wanted=()):
        path.write_text(text)
        r = sp.run([*LASER, "build", path, "-o", folder / "result.c"], text=True, capture_output=True, timeout=30)
        if r.returncode:
            assert wanted and r.returncode == 2 and "words.lsr:" in r.stderr, r
            assert all(kind in r.stderr for kind in wanted), r
        return r.returncode == 0

    assert compiles(source)
    rejected = []
    value = "Value" if source == COARSE else "Number"
    types = [("Low", "High"), ("Number", "Flag"), (value, "Slot"), ("Slot", value), ("Number", "Absent")]
    for (original, error), pair in zip(MISTAKES, types):
        assert source.count(original) == 1
        rejected.append(not compiles(source.replace(original, error), pair))
    return rejected


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        coarse = trial(Path(tmp), COARSE)
        narrow = trial(Path(tmp), NARROW)
        assert coarse == [False, False, True, True, False] and all(narrow), (coarse, narrow)
        # An explicit wrong constructor is accepted even when every misuse below it is caught.
        assert trial(Path(tmp), NARROW.replace("Low(bits: lo)", "Low(bits: hi)")) == narrow
        print("coarse 2/5, narrow 5/5, bad constructor still accepted")
