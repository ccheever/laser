#!/usr/bin/env python3
"""[observed] Compare Lean words to freshly assembled, relocation-free Mach-O bytes.
[inferred] --generate refreshes Image.lean; the default only verifies it.
"""
import argparse
import hashlib
import os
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
    cursor, sections, symtab, section_count = 32, [], None, 0
    for _ in range(ncmds):
        cmd, size = struct.unpack_from('<II', data, cursor)
        if cmd == 0x19:  # LC_SEGMENT_64
            nsects = struct.unpack_from('<I', data, cursor + 64)[0]
            for j in range(nsects):
                section_count += 1
                at = cursor + 72 + 80 * j
                name = data[at:at + 16].rstrip(b'\0')
                segment = data[at + 16:at + 32].rstrip(b'\0')
                _, length, offset, _, _, nreloc = struct.unpack_from('<QQIIII', data, at + 32)
                assert nreloc == 0, 'unexpected section relocation'
                if (segment, name) == (b'__TEXT', b'__text'):
                    assert section_count == 1, '__text must be section 1'
                    sections.append(data[offset:offset + length])
        elif cmd == 0x2:  # LC_SYMTAB
            assert symtab is None, 'multiple symbol tables'
            symtab = struct.unpack_from('<4I', data, cursor + 8)
        cursor += size
    assert symtab is not None, 'missing symbol table'
    symoff, nsyms, stroff, strsize = symtab
    strings = data[stroff:stroff + strsize]
    symbols = []
    for j in range(nsyms):
        strx, kind, section, _, value = struct.unpack_from('<IBBHQ', data, symoff + 16*j)
        name = strings[strx:].split(b'\0', 1)[0]
        if name == b'_lz4_block_decode':
            symbols.append((kind, section, value))
    assert len(symbols) == 1, 'expected one decoder symbol'
    kind, section, value = symbols[0]
    assert kind & 0x0e == 0x0e and kind & 0xe0 == 0, 'decoder must be a section symbol'
    assert section == 1 and value == 0, f'decoder entry moved: section={section}, value={value}'
    assert len(sections) == 1
    code = sections[0]
    assert len(code) == 1000, f'expected 250 words, got {len(code)} bytes'
    digest = hashlib.sha256(code).hexdigest()
    assert digest == PIN, f'image changed: {digest}'
    return code


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--generate', action='store_true')
    parser.add_argument('--image', type=Path, help='verify an archived Image.lean against the same assembly')
    args = parser.parse_args()
    code = assemble()
    path = args.image or HERE / 'Lz4W/Image.lean'
    words = struct.unpack('<250I', code)
    if args.generate:
        wordfile = HERE / 'raw/words.txt'
        wordfile.write_text(''.join(str(w) + '\n' for w in words))
        # This executable is an untrusted producer; decoded_eq checks every entry.
        exported = subprocess.check_output(
            ['lake', 'env', 'lean', '--run', 'tools/ExportTable.lean', str(wordfile)],
            cwd=HERE, text=True,
            env={**os.environ, 'LAKE_JOBS': '1', 'LEAN_NUM_THREADS': '1'})
        items = re.split(r'\n(?=Validator.Arm64.Instr\.)', exported.strip())
        items = [' '.join(item.split()).replace('Validator.Arm64.', 'Arm64.') for item in items]
        assert len(items) == len(words), 'incomplete decoded candidate'

        def tree(lo, hi, indent):
            if hi - lo == 1:
                return items[lo]
            mid = (lo + hi) // 2
            return (f'if n < {mid} then\n{indent}  ' + tree(lo, mid, indent + '  ') +
                    f'\n{indent}else\n{indent}  ' + tree(mid, hi, indent + '  '))

        template = (HERE / 'image-template.txt').read_text()
        path.write_text(template.replace('WORDS', '\n'.join(f'  0x{w:08x},' for w in words))
                       .replace('TABLE', tree(0, len(items), '  ')))
    text = path.read_text().split('def words : List (BitVec 32) := [', 1)[1].split(']', 1)[0]
    lean_words = [int(w, 16) for w in re.findall(r'0x[0-9a-fA-F]+', text)]
    assert list(words) == lean_words, 'Lean image differs from assembled words'
    assert struct.pack('<250I', *lean_words) == code
    print(f'PASS: {len(words)} words / {len(code)} bytes; SHA-256 {PIN}')


if __name__ == '__main__':
    main()
