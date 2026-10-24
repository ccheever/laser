#!/usr/bin/env python3
"""[inferred] Assembler cross-check, not part of the trusted image producer.
@ref LLP 0002.003#34-producers — compare clang's bytes with the Lean constant.
"""
import argparse
import pathlib
import re
import subprocess
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[1]

def words(variant):
    text = (ROOT / ('Validator/Lower/Variant/StepImage.lean' if variant else 'Validator/Lower/IdentImage.lean')).read_text()
    literal = text.split('def words :')[1].split('def intended :')[0]
    return [int(w, 16) for w in re.findall(r'^  (0x[0-9a-f]{8})', literal, re.M)]

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--header', type=pathlib.Path)
    parser.add_argument('--variant', action='store_true')
    args = parser.parse_args()
    expected = words(args.variant)
    with tempfile.TemporaryDirectory(prefix='sc-lower-') as tmp:
        obj = pathlib.Path(tmp) / 'ident.o'
        subprocess.run(['clang', '-c', '-target', 'arm64-apple-macos',
                        str(ROOT / ('lower/ident_step2.s' if args.variant else 'lower/ident_step.s')), '-o', str(obj)], check=True)
        # [observed] Mach-O __text words and relocation report come from otool.
        text = subprocess.check_output(['otool', '-t', str(obj)], text=True)
        actual = [int(w, 16) for line in text.splitlines()
                  if re.match(r'^[0-9a-f]{16} ', line)
                  for w in line.split()[1:]]
        reloc = subprocess.check_output(['otool', '-r', str(obj)], text=True)
        assert 'relocation entries' not in reloc, reloc
        assert actual == expected, (actual, expected)
    if args.header:
        args.header.write_text(f'#define SC_LOWER_VARIANT {int(args.variant)}\n' +
                              'static const unsigned image_words[] = {\n' +
                              ',\n'.join(f'0x{w:08x}u' for w in expected) + '\n};\n')
    print(f'PASS: clang __text equals all {len(expected)} Lean words; no relocations')

if __name__ == '__main__':
    main()
