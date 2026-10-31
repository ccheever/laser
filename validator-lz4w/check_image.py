#!/usr/bin/env python3
"""[observed] Compare Lean words to freshly assembled, relocation-free Mach-O bytes.
[inferred] --generate refreshes Image.lean; the default only verifies it.
"""
import argparse
import hashlib
from pathlib import Path
import re
import struct
import subprocess

HERE = Path(__file__).resolve().parent
SOURCE = HERE.parent / 'showcase/decomp/proto/decode.s'
PIN = '0804d1d0f3d95f276823c50eeb9252fc80d8aff5d47a5580a5c06b9933a1bc44'


def assemble():
    raw = HERE / 'raw'
    raw.mkdir(exist_ok=True)
    obj = raw / 'decode.o'
    subprocess.run(['clang', '-c', '-target', 'arm64-apple-macos', str(SOURCE),
                    '-o', str(obj)], check=True)
    data = obj.read_bytes()
    magic, _, _, _, ncmds, _, _, _ = struct.unpack_from('<8I', data)
    assert magic == 0xfeedfacf, 'expected little-endian 64-bit Mach-O'
    cursor, sections = 32, []
    for _ in range(ncmds):
        cmd, size = struct.unpack_from('<II', data, cursor)
        if cmd == 0x19:  # LC_SEGMENT_64
            nsects = struct.unpack_from('<I', data, cursor + 64)[0]
            for j in range(nsects):
                at = cursor + 72 + 80 * j
                name = data[at:at + 16].rstrip(b'\0')
                segment = data[at + 16:at + 32].rstrip(b'\0')
                _, length, offset, _, _, nreloc = struct.unpack_from('<QQIIII', data, at + 32)
                assert nreloc == 0, 'unexpected section relocation'
                if (segment, name) == (b'__TEXT', b'__text'):
                    sections.append(data[offset:offset + length])
        cursor += size
    assert len(sections) == 1
    code = sections[0]
    assert len(code) == 1000, f'expected 250 words, got {len(code)} bytes'
    digest = hashlib.sha256(code).hexdigest()
    assert digest == PIN, f'image changed: {digest}'
    return code


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--generate', action='store_true')
    args = parser.parse_args()
    code = assemble()
    path = HERE / 'Lz4W/Image.lean'
    words = struct.unpack('<250I', code)
    if args.generate:
        template = (HERE / 'image-template.txt').read_text()
        path.write_text(template.replace('WORDS', '\n'.join(f'  0x{w:08x},' for w in words)))
    text = path.read_text().split('def words : List (BitVec 32) := [', 1)[1].split(']', 1)[0]
    lean_words = [int(w, 16) for w in re.findall(r'0x[0-9a-fA-F]+', text)]
    assert list(words) == lean_words, 'Lean image differs from assembled words'
    assert struct.pack('<250I', *lean_words) == code
    print(f'PASS: {len(words)} words / {len(code)} bytes; SHA-256 {PIN}')


if __name__ == '__main__':
    main()
