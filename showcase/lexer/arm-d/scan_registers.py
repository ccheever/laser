#!/usr/bin/env python3
"""Independent static operand audit of every selectable literal image.

No imports from the compiler, Lean decoder, writer or literal checker. Unknown
encodings fail closed. This deliberately small decoder accepts only the scalar
forms present in these images, not the entire A64 ISA. It is evidence beside
the theorem: preservation of temporarily used callee saves is proved in Lean.
"""
# @ref LLP 0002.003#37-linux-on-arm64 — check the actual words at the Linux ABI boundary
import argparse
import collections
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent
IMAGES = ("s3", "s4homes", "s4recipe", "s4v2", "s4lite", "inline", "promote", "clean", "tune", "shape")


def decode(w):
    """Return (form, read registers, written registers), including implicit LR.

    A64 operand fields: Rd/Rt[4:0], Rn[9:5], Ra[14:10], Rm[20:16].
    Decode the opcode *before* treating a field as a register. Register 31
    means ZR except for the explicitly SP-permitting forms below.
    """
    d, n, m, a = w & 31, (w >> 5) & 31, (w >> 16) & 31, (w >> 10) & 31

    def reg(i, sp=False):
        return {"sp"} if i == 31 and sp else set() if i == 31 else {f"x{i}"}

    def result(form, reads=(), writes=(), flags=False):
        return form, set(reads), set(writes) | ({"nzcv"} if flags else set())

    if w & 0x7C000000 == 0x14000000:  # B / BL: immediate is not a register.
        return result("bl" if w >> 31 else "b", writes={"x30"} if w >> 31 else ())
    if w & 0xFF000010 == 0x54000000:
        return result("b.cond", {"nzcv"})
    if w & 0x7E000000 == 0x34000000:
        return result("cbz/cbnz", reg(d))
    if w & 0x7E000000 == 0x36000000:
        return result("tbz/tbnz", reg(d))
    if w & 0xFFFFFC1F in (0xD61F0000, 0xD65F0000):
        return result("br/ret", reg(n))
    if w & 0x3B000000 == 0x39000000 and w & 0x04800000 == 0:
        load = bool(w & 0x00400000)
        return result("ldr/str.unsigned", reg(n, True) | (set() if load else reg(d)),
                      reg(d) if load else ())
    if w & 0x3B200C00 == 0x38200800 and not w & 0x04000000:  # LDR/STR (register offset).
        size, opc, option = w >> 30, (w >> 22) & 3, (w >> 13) & 7
        if option not in (2, 3, 6, 7) or (size == 3 and opc >= 2) or (size == 2 and opc == 3):
            raise ValueError("unsupported register-offset load/store")
        load = opc != 0
        return result("ldr/str.register", reg(n, True) | reg(m) | (set() if load else reg(d)),
                      reg(d) if load else ())
    if w & 0x1F800000 == 0x12000000:  # Logical (immediate).
        sf, opc, wide = w >> 31, (w >> 29) & 3, (w >> 22) & 1
        imms = (w >> 10) & 63
        length = ((wide << 6) | (~imms & 63)).bit_length() - 1
        if (not sf and wide) or length < 1 or imms & ((1 << length) - 1) == (1 << length) - 1:
            raise ValueError("reserved logical immediate")
        return result("logical.immediate", reg(n), reg(d, opc != 3), opc == 3)
    if w & 0x1F800000 == 0x11000000:  # ADD/SUB immediate.
        flags = bool(w & (1 << 29))
        return result("add/sub.immediate", reg(n, True), reg(d, not flags), flags)
    if w & 0x1F200000 == 0x0B000000 and (w >> 22) & 3 != 3:
        if (w >> 10) & 63 >= (64 if w >> 31 else 32):
            raise ValueError("reserved shift amount")
        return result("add/sub.shifted", reg(n) | reg(m), reg(d), bool(w & (1 << 29)))
    if w & 0x1FE00000 == 0x0B200000 and (w >> 10) & 7 <= 4:
        flags = bool(w & (1 << 29))
        return result("add/sub.extended", reg(n, True) | reg(m), reg(d, not flags), flags)
    if w & 0x1F000000 == 0x0A000000:
        if (w >> 10) & 63 >= (64 if w >> 31 else 32):
            raise ValueError("reserved logical shift")
        return result("logical.shifted", reg(n) | reg(m), reg(d), (w >> 29) & 3 == 3)
    if w & 0x1F800000 == 0x12800000:
        op = (w >> 29) & 3
        if op == 1 or (not w >> 31 and (w >> 21) & 3 > 1):
            raise ValueError("reserved move-wide encoding")
        return result("movn/movz/movk", reg(d) if op == 3 else (), reg(d))
    if w & 0x1F800000 == 0x13000000:
        width = 64 if w >> 31 else 32
        if ((w >> 29) & 3 not in (0, 2) or (w >> 22) & 1 != w >> 31
                or (w >> 16) & 63 >= width or (w >> 10) & 63 >= width):
            raise ValueError("reserved bitfield encoding")
        return result("sbfm/ubfm", reg(n), reg(d))
    if w & 0x7FE0FC00 in (0x1AC02000, 0x1AC02400, 0x1AC02800):
        return result("lslv/lsrv/asrv", reg(n) | reg(m), reg(d))
    if w & 0x7FE00000 == 0x1B000000:
        return result("madd/msub", reg(n) | reg(m) | reg(a), reg(d))
    if w & 0x1F000000 == 0x10000000:
        return result("adr/adrp", writes=reg(d))
    if w & 0x7FE00C00 in (0x1A800000, 0x1A800400, 0x5A800000, 0x5A800400):
        return result("csel/csinc/csinv/csneg", reg(n) | reg(m) | {"nzcv"}, reg(d))
    raise ValueError(f"unsupported instruction 0x{w:08x}")


def violations(reads, writes):
    # A stricter sufficient audit than semantic preservation: no access at all
    # to x18/x29/SP, no x6 writes, and no unrecognized SIMD/system instruction.
    return ((reads | writes) & {"x18", "x29", "sp"}) | (writes & {"x6"})


def scan(selection):
    directory = ROOT / "image" / ("" if selection == "s3" else selection)
    manifest = json.loads((directory / "lexer-image.json").read_text())
    lines = (directory / "lexer-image.words").read_text().splitlines()
    delimiter = lines.index("words")
    words = [int(w, 16) for line in lines[delimiter + 1:] for w in line.split()]
    bitmap = [int(b) for line in lines[:delimiter] if line.startswith("codeBitmap ")
              for b in line.split()[1:]]
    assert words == [int(w, 16) for w in manifest["words"]], "literal/JSON mismatch"
    assert len(bitmap) == len(words) and set(bitmap) <= {0, 1}, "invalid code bitmap"
    assert sum(bitmap) == manifest["codeWords"], "code count mismatch"
    digest = hashlib.sha256(b"".join(w.to_bytes(4, "little") for w in words)).hexdigest()
    assert digest == manifest["wordsSha256"], "image hash mismatch"
    reads, writes, forms = collections.Counter(), collections.Counter(), collections.Counter()
    problems, x18 = [], []
    for i, (w, code) in enumerate(zip(words, bitmap)):
        if not code:
            continue
        try:
            form, rd, wr = decode(w)
            forms[form] += 1
            reads.update(rd)
            writes.update(wr)
            if "x18" in rd | wr:
                x18.append({"byte": 4 * i, "word": f"0x{w:08x}",
                            "read": "x18" in rd, "write": "x18" in wr})
            bad = violations(rd, wr)
            if bad:
                problems.append(f"{4*i:#x}: {w:08x}: forbidden access {sorted(bad)}")
        except ValueError as error:
            problems.append(f"{4*i:#x}: {error}")
    report = dict(image=selection, sha256=digest, words=len(words), code_words=sum(bitmap),
                  decoded=sum(forms.values()), reads=dict(sorted(reads.items())),
                  writes=dict(sorted(writes.items())), forms=dict(sorted(forms.items())),
                  x18_accesses=x18, violations=problems)
    print(json.dumps(report, sort_keys=True))
    return not problems


def self_test():
    cases = [
        (0xAA1203E0, {"x18"}, {"x0"}),  # MOV x0,x18
        (0xAA0003F2, {"x0"}, {"x18"}),
        (0xF94000D2, {"x6"}, {"x18"}),
        (0xF90000D2, {"x6", "x18"}, set()),
        (0xF94003E0, {"sp"}, {"x0"}),
        (0xF2800012, {"x18"}, {"x18"}),  # MOVK reads its old destination.
        (0xD65F03C0, {"x30"}, set()),
        (0x94000012, set(), {"x30"}),  # Immediate bits are not x18.
        (0xD2800240, set(), {"x0"}),
        (0xAA1F03E0, set(), {"x0"}),
        (0x386D6823, {"x1", "x13"}, {"x3"}),  # LDRB w3, [x1, x13]
        (0x382D6823, {"x1", "x13", "x3"}, set()),  # STRB w3, [x1, x13]
        (0x38726823, {"x1", "x18"}, {"x3"}),  # an x18 index is still seen.
        (0xB27B0091, {"x4"}, {"x17"}),  # ORR x17, x4, #0x20
        (0xB27B0092, {"x4"}, {"x18"}),
    ]
    for word, reads, writes in cases:
        _, actual_reads, actual_writes = decode(word)
        assert (actual_reads, actual_writes) == (reads, writes), hex(word)
    assert violations({"sp"}, set()) == {"sp"}
    assert violations(set(), {"x6"}) == {"x6"}
    assert not violations({"x19", "x6"}, {"x19", "x30"})
    for word in (0xD503201F, 0xFFFFFFFF, 0x4F00E400, 0x386D0823, 0x327F7C00, 0x92400000 | (63 << 10)):
        try:
            decode(word)
        except ValueError:
            continue
        raise AssertionError(f"accepted unsupported {word:08x}")
    print(f"register decoder: {len(cases)} operand cases, 3 policy cases, 6 unknown cases passed")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--image", choices=IMAGES, action="append")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
    else:
        raise SystemExit(0 if all([scan(image) for image in args.image or IMAGES]) else 1)
