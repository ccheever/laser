#!/usr/bin/env python3
"""[inferred] Copy-elision ablations of the verified upstream source, never a decoder arm.

Only the no-dictionary, full-block entry is called. Compressed-token control flow
and cursor updates remain; stores and their dependent loads are selectively erased.
All eight masks permit a Shapley attribution, with code-layout noise reported.
"""
from pathlib import Path
import re
import subprocess
import sys


def transform(source):
    start = source.index('LZ4_decompress_generic(')
    end = source.index('/*===== Instantiate the API decoding functions.', start)
    prefix, body, suffix = source[:start], source[start:end], source[end:]
    edits = []
    calls = list(re.finditer(r'\b(LZ4_memcpy|LZ4_memmove|LZ4_wildCopy8|LZ4_wildCopy32|LZ4_memcpy_using_offset|LZ4_write32)\s*\(', body))
    for match in calls:
        pos, depth = match.end(), 1
        while depth:
            if body[pos] == '(':
                depth += 1
            elif body[pos] == ')':
                depth -= 1
            pos += 1
        assert body[pos] == ';', body[match.start():pos+30]
        call = body[match.start():pos+1]
        # [inferred] ip only sources literals; match/dict/zero writes belong to match copy.
        literal = bool(re.search(r'\(op, ip,', call))
        condition = '(DECOMP_MASK & 1)' if literal else '((offset < 16) ? (DECOMP_MASK & 2) : (DECOMP_MASK & 4))'
        edits.append((match.start(), pos+1, f'if ({condition}) {{ {call} }}'))
    for match in re.finditer(r'op\[[0-3]\] = match\[[0-3]\];', body):
        edits.append((match.start(), match.end(), f'if (DECOMP_MASK & 2) {{ {match[0]} }}'))
    needle = 'while (op < cpy) { *op++ = *match++; }'
    assert body.count(needle) == 1
    pos = body.index(needle)
    edits.append((pos, pos+len(needle), f'if ((offset < 16) ? (DECOMP_MASK & 2) : (DECOMP_MASK & 4)) {{ {needle} }} else {{ match += cpy-op; op = cpy; }}'))
    for start, end, text in sorted(edits, reverse=True):
        body = body[:start] + text + body[end:]
    assert len(calls) == 26, len(calls)
    return prefix + body + suffix, len(edits)


def exact_copies(source):
    start = source.index('LZ4_decompress_generic(')
    end = source.index('/*===== Instantiate the API decoding functions.', start)
    body = source[start:end]
    for before, after, count in [
        ('LZ4_memcpy(op, ip, 16);', 'LZ4_memcpy(op, ip, length);', 2),
        ('LZ4_wildCopy32(op, ip, op+length);', 'LZ4_memcpy(op, ip, length);', 1),
        ('LZ4_wildCopy8(op, ip, cpy);', 'LZ4_memcpy(op, ip, (size_t)(cpy-op));', 1),
    ]:
        assert body.count(before) == count, before
        body = body.replace(before, after)
    groups = [
        ('LZ4_memcpy(op, match, 8);\n                        LZ4_memcpy(op+8, match+8, 8);\n                        LZ4_memcpy(op+16, match+16, 2);',
         'decomp_exact_match(op, match, length);'),
        ('LZ4_memcpy(op + 0, match + 0, 8);\n                    LZ4_memcpy(op + 8, match + 8, 8);\n                    LZ4_memcpy(op +16, match +16, 2);',
         'decomp_exact_match(op, match, length + MINMATCH);'),
        ('if (unlikely(offset<16)) {\n                LZ4_memcpy_using_offset(op, match, cpy, offset);\n            } else {\n                LZ4_wildCopy32(op, match, cpy);\n            }',
         'decomp_exact_match(op, match, length);'),
    ]
    for before, after in groups:
        assert body.count(before) == 1, before
        body = body.replace(before, after)
    begin = body.index('            if (unlikely(offset<8)) {')
    finish = body.index('            op = cpy;   /* wildcopy correction */', begin)
    body = body[:begin] + '''            if (cpy > oend-LASTLITERALS) goto _output_error;
            decomp_exact_match(op, match, length);
''' + body[finish:]
    helper = '''LZ4_FORCE_INLINE void decomp_exact_match(BYTE* dst, const BYTE* src, size_t n) {
    for (size_t i=0; i<n; ++i) dst[i] = src[i];
}
'''
    insertion = source[:start].rfind('LZ4_FORCE_INLINE int')
    assert insertion >= 0
    return source[:insertion]+helper+source[insertion:start]+body+source[end:]


def main():
    vendor, original_object, out = map(Path, sys.argv[1:])
    original = (vendor/'lz4.c').read_text()
    source, edits = transform(original)
    symbols = []
    for line in subprocess.check_output(['nm', '-gU', original_object], text=True).splitlines():
        parts = line.split()
        if len(parts) == 3 and parts[1] in ('T', 'D', 'S', 'B'):
            symbols.append(parts[2].removeprefix('_'))
    assert 'LZ4_decompress_safe' in symbols
    for mask in range(8):
        renames = ''.join(f'#define {name} decomp_m{mask}_{name}\n' for name in symbols)
        path = out/f'profile-{mask}.c'
        path.write_text(f'#define DECOMP_MASK {mask}\n'+renames+source)
        subprocess.run(['clang', '-std=c11', '-O3', '-mcpu=native', '-DNDEBUG', '-g', '-fPIC', '-w', '-c', path,
                        '-I', vendor, '-o', out/f'profile-{mask}.o'], check=True)
    renames = ''.join(f'#define {name} decomp_exact_{name}\n' for name in symbols)
    exact = out/'profile-exact.c'
    exact.write_text(renames+exact_copies(original))
    subprocess.run(['clang', '-std=c11', '-O3', '-mcpu=native', '-DNDEBUG', '-g', '-fPIC', '-w', '-c', exact,
                    '-I', vendor, '-o', out/'profile-exact.o'], check=True)
    (out/'profile-transform.txt').write_text(f'{edits} guarded memory sites; eight masks; upstream global symbols renamed; no dictionary/partial calls; separate exact-copy variant\n')


if __name__ == '__main__':
    main()
