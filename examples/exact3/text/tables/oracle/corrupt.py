"""Exercise unreachable mapped_glyph failures using the first eight palette slots."""
import ctypes
import json
import os
from pathlib import Path
import subprocess
import sys

work = Path(os.environ["TMPDIR"])
os.chdir(work)
source = Path("tables.lsrk").read_text()
prefix = 'const TT_GLYPH_DELTAS: Slice[u8]=b"'
# (source, pinned packed delta, replacement scalar, replacement kind)
# The first two cases retain round one's probes. The other cases include
# the exact packed boundaries and each second-round audit witness.
cases = [
    (0x28, 5, 0xd800, 1), (0x29, -2, 0x110000, 2),
    (0x3c, 8, 0xd800, 0), (0x3e, -8, 0x110000, 0),
    (0x5b, 9, 0xdfff, 1), (0x5d, -6, 0x110000, 1),
    (0xab, 64, 0xdfff, 3), (0xbb, -64, 0xdfff, 0),
]


def literal(words):
    raw = b"".join(word.to_bytes(4, "little", signed=True) for word in words)
    return prefix + "".join(f"\\x{x:02x}" for x in raw)


old = literal(entry for _, entry, _, _ in cases)
assert source.count(old) == 1
bad = literal(((target - cp) << 2) | kind for cp, _, target, kind in cases)
source = source.replace(old, bad)
link = "-dynamiclib" if sys.platform == "darwin" else "-shared"


def probe(name, code):
    Path(name + ".lsrk").write_text(code)
    build = [os.environ["LASER"], "build", name + ".lsrk", "--release", "--lean"]
    subprocess.run(build + ["--target=native64", "--emit-abi", name], check=True, stdout=subprocess.PIPE)
    subprocess.run(build + ["--target=wasm32", "-o", name + ".wasm"], check=True, stdout=subprocess.PIPE)
    subprocess.run(["clang", "-std=c11", "-O3", "-ffp-contract=off", "-fPIC", link,
                    f"{name}/{name}.c", "-o", name + ".dylib"], check=True)
    lib = ctypes.CDLL(str(work / (name + ".dylib")))
    native = []
    for cp, _, _, _ in cases:
        for fn in (lib.laser_tt_bidi_mirroring_glyph, lib.laser_tt_bidi_bracket):
            out = ctypes.c_uint32(0xdeadbeef)
            status = fn(cp, ctypes.byref(out))
            native.append([status, None if status else out.value])
    wasm = subprocess.check_output(["node", "--input-type=module", "-e", """
import fs from 'node:fs';
const {instance} = await WebAssembly.instantiate(fs.readFileSync(process.argv[1]));
const k = instance.exports, dst = k.memory.grow(1) * 65536;
const view = new DataView(k.memory.buffer);
const result = [];
for (const [cp] of JSON.parse(process.argv[2])) {
    for (const fn of [k.laser_tt_bidi_mirroring_glyph, k.laser_tt_bidi_bracket]) {
        const status = fn(cp, dst);
        result.push([status, status ? null : view.getUint32(dst, true)]);
    }
}
console.log(JSON.stringify(result));
""", name + ".wasm", json.dumps(cases)])
    assert json.loads(wasm) == native, name
    return native


expected = []
for _, _, _, kind in cases:
    expected.extend([[4, None], [4, None] if kind in (1, 2) else [0, 0]])
actual = probe("invalid", source)
assert actual == expected, actual
print("Invalid glyphs trapped on both targets", json.dumps(cases))
for name, guard, weakened, index in [
    ("n3", "pair>0x37fff", "pair>0x37ffb", 4),
    ("n3b", "pair<=0x43ffff", "pair<=0x440001", 5),
    ("n3c", "pair<0x36000", "pair<0x36001", 2),
]:
    assert source.count(guard) == 1
    result = probe(name, source.replace(guard, weakened))
    _, _, target, kind = cases[index]
    assert result != expected and result[index * 2] == [0, target], name
    assert result[index * 2 + 1] == [0, (target << 2) | kind if kind else 0], name
    print("Glyph probe refused", name, "on native64 and wasm32")
