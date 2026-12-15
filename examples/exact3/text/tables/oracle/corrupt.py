"""Corrupt the opening parenthesis delta. Rust's mapped_glyph expects a scalar."""
import ctypes
import os
from pathlib import Path
import subprocess
import sys

work = Path(os.environ["TMPDIR"])
os.chdir(work)
source = Path("tables.lsrk").read_text()
prefix = 'const TT_GLYPH_DELTAS: Slice[u8]=b"'
original = prefix + r"\x05\x00\x00\x00"
assert source.count(original) == 1


# First two tags map '(' and ')' respectively. Retain bracket kinds.
def delta(cp, target, kind):
    word = ((target - cp) << 2) | kind
    return "".join(f"\\x{x:02x}" for x in word.to_bytes(4, "little"))


old = original + r"\xfe\xff\xff\xff"
assert old in source
Path("invalid.lsrk").write_text(source.replace(old, prefix + delta(40, 0xd800, 1) + delta(41, 0x110000, 2)))
build = [os.environ["LASER"], "build", "invalid.lsrk", "--release", "--lean"]
subprocess.run(build + ["--target=native64", "--emit-abi", "invalid"], check=True, stdout=subprocess.PIPE)
subprocess.run(build + ["--target=wasm32", "-o", "invalid.wasm"], check=True)
link = "-dynamiclib" if sys.platform == "darwin" else "-shared"
subprocess.run(["clang", "-std=c11", "-O3", "-ffp-contract=off", "-fPIC", link,
                "invalid/invalid.c", "-o", "invalid.dylib"], check=True)
lib = ctypes.CDLL(str(work / "invalid.dylib"))
for cp in (40, 41):
    for fn in (lib.laser_tt_bidi_mirroring_glyph, lib.laser_tt_bidi_bracket):
        out = ctypes.c_uint32(0xdeadbeef)
        status = fn(cp, ctypes.byref(out))
        assert status == 4, (cp, fn.__name__, status, hex(out.value))
subprocess.run(["node", "--input-type=module", "-e", """
import fs from 'node:fs';
import assert from 'node:assert/strict';
const {instance} = await WebAssembly.instantiate(fs.readFileSync('invalid.wasm'));
const k = instance.exports, dst = k.memory.grow(1) * 65536;
for (const cp of [40, 41]) {
    assert.equal(k.laser_tt_bidi_mirroring_glyph(cp, dst), 4);
    assert.equal(k.laser_tt_bidi_bracket(cp, dst), 4);
}
"""], check=True)
print("Invalid glyphs trapped on both targets")
