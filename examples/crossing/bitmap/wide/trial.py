"""Controlled widening experiment. Leave both original authors' files intact."""
from pathlib import Path
import json
import os
import shutil
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import run as base

run = base.run
ARMS = ["gold", "wide", "split", "short", "early", "byte"]
NAMES = "tile.pair,tile.odd,tile.total"


def change(text, old, new):
    assert old in text, old
    return text.replace(old, new)


def variant(name):
    src = (HERE/"tile.lsrk").read_text()
    if name in ("byte", "gold"):
        src = (HERE.parent/"gold/tile.lsrk").read_text()
    if name in ("early", "gold"):
        return src
    # Keep each pinned schedule readable in K. Substitute only the step.
    step = name if name in ("byte", "front") else "wide"
    src = src[:src.index("fn pair(")] + (HERE/(step+".lsrk.in")).read_text() + "\n" + src[src.index("// Combining"):]
    if name == "short":
        return change(src, "16376", "120")
    if name == "overflow":
        return change(src, "16376", "16384")
    if name == "merge":
        start = src.index(' "uaddlv s2')
        end = src.index("\npub fn scan", start)
        return src[:start]+''' "add v0.8h, v0.8h, v1.8h" "uaddlv s2, v0.8h" "umov w1, v2.s[0]" words 0x4e618400 0x6e703802 0x0e043c41
  facets no_gc, fuel
  certify no_alloc
  return u16x4_sum(u16x4_add_wrap(w,y))+%u16x4_sum(u16x4_add_wrap(x,z))
'''+src[end:]
    if name != "split":
        return src
    for d, s in [(0,2), (1,3), (0,6), (1,7)]:
        op = f'"uadalp v{d}.8h, v{s}.16b" '
        word = 0x6e206800 + s*32 + d
        new = f'"uaddlp v{s}.8h, v{s}.16b" "add v{d}.8h, v{d}.8h, v{s}.8h" '
        words = [0x6e202800 + s*33, 0x4e608400 + (s<<16) + 33*d]
        src = change(src, op, new)
        src = change(src, f" 0x{word:08x}", "".join(f" 0x{w:08x}" for w in words))
    return src


def build(root, name):
    src = root/name
    src.mkdir()
    shutil.copy(HERE/"pixels.lsrk", src)
    (src/"tile.lsrk").write_text(variant(name))
    for mode in ("portable", "native"):
        prefix = ("portable_" if mode == "portable" else "") + name + "_"
        flags = ["--portable-blocks"]
        if mode == "native":
            flags = ["--prove-asm", "--asm-only", NAMES, "--emit-caller", "pixels.different",
                     "--require-loop-words", "pixels.value_different=tile.pair"]
        text = run(src, os.environ["LASER"], "build", "pixels.lsrk", "--release", "--json", *flags,
                   "--symbol-prefix", prefix, "--codegen-group", "tile,pixels",
                   "--value-result", "pixels.different,tile.scan", "--value-calls",
                   "--emit-abi", mode, "--static-lib", mode+"/lib.a")
        if mode == "native":
            j = json.loads(text)
            assert sorted(j["selected"]) == sorted(NAMES.split(","))
            assert not j["linked_verified"] and not j["caller_verified"]
            assert j["caller_model"]["roots"][0]["name"] == "pixels.different"
            print(name, j["native"]["loop_words"]["instructions"], j["archive_blake3"], flush=True)


def prepare(root):
    root.mkdir()
    for name in ARMS+["overflow", "merge"]:
        build(root, name)


if __name__ == "__main__":
    assert __debug__
    prepare(Path(sys.argv[1]).resolve())
