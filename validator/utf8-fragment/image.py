#!/usr/bin/env python3
"""[inferred] Extract the frozen __text image for the executable lowering audit.
@ref LLP 0002.003#34-producers — assembler output is evidence, not trusted proof.
"""
import hashlib
from pathlib import Path
import re
import struct
import subprocess

ROOT = Path(__file__).resolve().parents[2]
RAW = Path(__file__).resolve().parent / "raw"
RAW.mkdir(parents=True, exist_ok=True)
source = ROOT / "showcase/utf8/arm-d/validate.s"
assert hashlib.sha256(source.read_bytes()).hexdigest() == (
    "9e45863d59b9b59839a3e3562618259779e042f0093d461e8dfc1147c6c11742"
)
obj = RAW / "validate.o"
subprocess.run(["clang", "-c", "-target", "arm64-apple-macos", str(source), "-o", str(obj)], check=True)
text = subprocess.check_output(["otool", "-t", str(obj)], text=True)
words = [int(w, 16) for line in text.splitlines() if re.match(r"^[0-9a-f]{16} ", line)
         for w in line.split()[1:]]
relocs = subprocess.check_output(["otool", "-r", str(obj)], text=True)
assert "relocation entries" not in relocs, relocs
image = struct.pack(f"<{len(words)}I", *words)
assert len(words) == 244, len(words)
digest = hashlib.sha256(image).hexdigest()
assert digest == "2887d9b8f7b6d6d7c16882478fc486847fda202e7d81d58f36c2c3da76827301", digest
(RAW / "image.bin").write_bytes(image)
print(f"PASS: frozen source and 976-byte image hashes; 196 code + 48 pool words; no relocations; SHA-256={digest}")
