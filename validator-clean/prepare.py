#!/usr/bin/env python3
"""Reproduce the prescribed cleanup and propose its position certificate.

@ref LLP 0002.003#34-producers — untrusted data; Lean rechecks consumed facts.
No allocation, recipe, layout transformation, or search is added here.
"""
import argparse
import hashlib
import importlib.util
import json
from pathlib import Path
import shutil
import struct

PACKAGE = Path(__file__).resolve().parent
ROOT = PACKAGE.parent
RAW = PACKAGE / 'raw/clean'
BASE = ROOT / 'validator-promote/raw/promote'
SOURCE_PIN = 'a9fd84d5ef53959f37470ea4bd7293bbd264f76ee5848a0d46f280c52622159a'
CLEAN_PIN = '99cc5f2fad17ba8488425cc67f86d6d5e122e7917616ba141c6cd6751f43ce2c'


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def write(name, value):
    (RAW / name).write_text(json.dumps(value, indent=2)+'\n')


def prepare(inputs_only=False):
    RAW.mkdir(parents=True, exist_ok=True)
    if not inputs_only:
        (RAW / 'bins').mkdir(exist_ok=True)
    assert digest(BASE / 'promotion-only.bin') == SOURCE_PIN
    assert digest(BASE / 'promotion-clean.bin') == CLEAN_PIN
    for name in ('promotion-only', 'promotion-clean'):
        for suffix in ('.bin', '.s', '.json', '-image.json'):
            shutil.copy2(BASE / (name+suffix), RAW / (name+suffix))
    if not inputs_only:
        for name in ('promotion-clean', 'promotion-clean-count', 'arm-b'):
            shutil.copy2(BASE / 'bins' / name, RAW / 'bins' / name)
    spec = importlib.util.spec_from_file_location('inline_screen', ROOT / 'validator-inline/screen.py')
    common = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(common)
    common.RAW = common.image.RAW = common.shape.RAW = RAW
    manifest, original, functions = common.instrument.load_generated('promotion-only')
    code = dict(original)
    passes = []
    for iteration in range(12):
        forward = common.optimize.forward(code, functions)
        dead = common.optimize.dead(code)
        passes.append(dict(iteration=iteration, forward=forward, dead=dead))
        if not forward+dead:
            break
    common.image.emit(manifest, original, functions, 'clean-rebuilt',
        {pc: ([text] if text else []) for pc, text in code.items() if text != original[pc]})
    rebuilt, _, _ = common.instrument.load_generated('clean-rebuilt')
    data = struct.pack('<'+str(len(rebuilt['words']))+'I',
        *[int(word, 0) for word in rebuilt['words']])
    (RAW / 'clean-rebuilt.bin').write_bytes(data)
    assert data == (RAW / 'promotion-clean.bin').read_bytes()
    position = 0
    rows = []
    for pc, text in code.items():
        assert pc == len(rows)*4
        rows.append(dict(index=pc//4, point=position, width=bool(text),
            source=original[pc], target=text))
        position += bool(text)
    assert len(rows) == 8985 and position == 6027
    write('certificate.json', dict(sourceSha256=SOURCE_PIN, cleanSha256=CLEAN_PIN,
        points=[row['point'] for row in rows]+[position],
        widths=[row['width'] for row in rows], rows=rows, passes=passes))
    write('reproduction.json', dict(exact=True, sourceWords=len(manifest['words']),
        sourceCodeWords=manifest['codeWords'], words=len(data)//4,
        codeWords=position, removedWords=len(rows)-position, imageSha256=digest(RAW / 'clean-rebuilt.bin'), passes=passes))
    if not inputs_only:
        with (RAW / 'SHA256SUMS').open('w') as sums:
            for name in ('promotion-clean.bin', 'bins/promotion-clean', 'bins/promotion-clean-count'):
                sums.write(digest(RAW / name)+'  '+name+'\n')
    print((RAW / 'reproduction.json').read_text())


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--inputs-only', action='store_true',
        help='reproduce proof inputs without copying benchmark executables')
    prepare(parser.parse_args().inputs_only)
