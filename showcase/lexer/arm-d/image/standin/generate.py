#!/usr/bin/env python3
"""[inferred] Lane E packaging fixture ONLY; this is NOT the lexer or a Lean export."""
# @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — fixture cannot supply theorem evidence
import hashlib
import json
from pathlib import Path
import struct

here = Path(__file__).resolve().parent
# [inferred] Hand-assembled: MOV X2,X1; MOVZ X0,#0; MOVZ X1,#0; RET X30.
# Five pool bytes plus three padding bytes exercise the non-code extent.
words = [0xAA0103E2, 0xD2800000, 0xD2800001, 0xD65F03C0, 0xEFBEADDE, 0x00000042]
data = b"".join(struct.pack("<I", w) for w in words)
manifest = {
    "format": "laser-arm64-image-v1",
    "symbol": "laser_lex_spans_d",
    "words": [f"0x{w:08x}" for w in words],
    "codeWords": 4,
    "entryOffset": 0,
    "pools": [{"name": "standin", "offset": 16, "bytes": 5}],
    "frameBytes": 25904,
    "frameAlign": 16,
    "entryRegisters": "x0=src x1=n x2=tokens x3=tokenCapacity x4=refusals x5=scratch x6=frames",
    "resultRegisters": "x0=ntok x1=nref x2=consumed",
    "frozenProgramHash": "STANDIN-NOT-THE-LEXER",
    "relationHash": "STANDIN-NO-THEOREM",
    "machineHash": "STANDIN-HAND-ASSEMBLED",
    "wordsSha256": hashlib.sha256(data).hexdigest(),
}
(here / "lexer-image.json").write_text(json.dumps(manifest, indent=2) + "\n")
# Deliberately generated from the source word list, never by reading the JSON.
(here / "lexer-image.words").write_text(
    "# STANDIN ONLY, NOT THE LEXER; no Lean theorem.\n"
    "laser-arm64-words-v1\nentryOffset 0\ncodeWords 4\nframeBytes 25904\nframeAlign 16\n"
    "codeBitmap 1 1 1 1 0 0\npool standin 16 5\nwords\n"
    + "".join(f"0x{w:08x}\n" for w in words)
)
