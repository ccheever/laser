#!/usr/bin/env python3
"""Compare the linked S1 primitive extent with all 84 original Lean words.

This checks byte identity only, not the experimental bridge or lexer theorem.
@ref LLP 0002.003#115-for-ccheever — splice an existing proved primitive unchanged.
"""
import pathlib
import re
import struct
import sys

import image


def check(binary):
    text = (image.ROOT / 'validator/Validator/Lower/IdentImage.lean').read_text()
    literal = text.split('def words :')[1].split('def intended :')[0]
    words = [int(w, 16) for w in re.findall(r'^  (0x[0-9a-f]{8})', literal, re.M)]
    assert len(words) == 84
    expected = struct.pack('<84I', *words)
    data = binary.read_bytes()
    assert struct.unpack_from('<I', data)[0] == 0xfeedfacf
    pos = 32
    for _ in range(struct.unpack_from('<I', data, 16)[0]):
        kind, size = struct.unpack_from('<II', data, pos)
        if kind == 0x19:
            for j in range(struct.unpack_from('<I', data, pos+64)[0]):
                sec = pos+72+80*j
                if data[sec:sec+16].rstrip(b'\0') == b'__text':
                    address, length, offset = struct.unpack_from('<QQI', data, sec+32)
                    symbols = image.run(['nm', '-n', str(binary)])
                    found = next(line for line in symbols.splitlines() if line.endswith(' _ident_step_image'))
                    start = int(found.split()[0], 16)-address
                    assert 0 <= start and start+len(expected) <= length
                    assert data[offset+start:offset+start+len(expected)] == expected
                    print(f'{binary.name}: all 84 linked S1 words equal the original Lean literal')
                    return
        pos += size
    raise ValueError('missing text')


if __name__ == '__main__':
    for arg in sys.argv[1:]:
        check(pathlib.Path(arg))
