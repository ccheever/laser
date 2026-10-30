#!/usr/bin/env python3
"""[observed] Quote exact changed chunks; verify the existing producer offline.

No timed/staged input is written. --regenerate replays all variants in raw/.
"""
import argparse
import hashlib
import importlib
import json
from pathlib import Path
import struct
import sys

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
EXPERIMENTS = ROOT / 'showcase/lexer/arm-d/experiments'
STAGED = EXPERIMENTS / 'raw/dscan'
SHAPE_SHA = '19a107f43d90f4a698555f82efd6f69f8974b2da8c0362fb749d348ef76a3480'
DSCAN_SHA = '15c204c800f6576163a778ee6902a94d9857d850d7bc14ca60d85416a43ef806'
SITES = [(1832, 1875), (3360, 3403), (3669, 3670, 4392, 4423),
         (76, 77, 4360, 4376)]


def sha(data):
    return hashlib.sha256(data).hexdigest()


def source():
    base = json.loads((ROOT / 'showcase/lexer/arm-d/image/shape/lexer-image.json').read_text())
    target = json.loads((STAGED / 'dscan-all.json').read_text())
    before = [int(w, 16) for w in base['words']]
    after = [int(w, 16) for w in target['words']]
    assert len(before) == len(after) == 6105
    assert sha(struct.pack('<6105I', *before)) == SHAPE_SHA
    assert sha(struct.pack('<6105I', *after)) == DSCAN_SHA
    return before, after


def quote(before, after):
    lines = ['import SShape.Image', '', '/-! [observed] Generated exact word chunks, including unchanged chunk suffixes.',
             '-- @ref LLP 0002.003#34-producers — quotations propose data; ImageCheck checks the full literal.',
             '-/', 'namespace SDscan.ImageData', 'open Validator',
             'set_option maxRecDepth 1000000', '',
             'def stage0 := SShape.bundle.words']
    state = before.copy()
    for stage, ranges in enumerate(SITES, 1):
        touched = set()
        for begin, end in zip(ranges[::2], ranges[1::2]):
            state[begin:end] = after[begin:end]
            touched.update(range(begin // 64, (end-1) // 64+1))
        lines += ['', f'def stage{stage} : Array (Array (BitVec 32)) :=', f'  stage{stage-1}']
        for chunk in sorted(touched):
            words = ', '.join(f'0x{w:08x}' for w in state[64*chunk:64*(chunk+1)])
            lines[-1] += f' |>.set! {chunk} #[{words}]'
    assert state == after
    lines += ['', 'def chunks (stage : Fin 5) : Array (Array (BitVec 32)) :=',
              '  match stage.val with', '  | 0 => stage0 | 1 => stage1 | 2 => stage2 | 3 => stage3 | _ => stage4',
              '', 'end SDscan.ImageData', '']
    return '\n'.join(lines)


def regenerate():
    sys.path.insert(0, str(EXPERIMENTS))
    producer = importlib.import_module('dscan')
    checker = importlib.import_module('dscan_check')
    producer.RAW = HERE / 'raw/regenerated'
    producer.generate()
    checker.audit()
    for name in producer.VARIANTS:
        for suffix in ['.words', '.json', '.bin']:
            file = name + suffix
            assert (producer.RAW / file).read_bytes() == (STAGED / file).read_bytes(), file
    # Counter insertion order depends on Python's set iteration in operands().
    # Preserve the staged report; check every value without re-blessing its bytes.
    assert json.loads((producer.RAW / 'audit.json').read_text()) == json.loads((STAGED / 'audit.json').read_text())
    print('All five variants: .words/.json/.bin byte-identical; audit.json values identical')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    parser.add_argument('--regenerate', action='store_true')
    args = parser.parse_args()
    if args.regenerate:
        regenerate()
    before, after = source()
    output = HERE / 'SDscan/ImageData.lean'
    text = quote(before, after)
    if args.check:
        assert output.read_text() == text, output
    else:
        output.write_text(text)
    raw = HERE / 'raw'
    raw.mkdir(exist_ok=True)
    (raw / 'dscan-all.bin').write_bytes(struct.pack('<6105I', *after))
    print('ImageData: 6105 words; 133 changed; SHA-256 ' + DSCAN_SHA)


if __name__ == '__main__':
    main()
