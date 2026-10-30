#!/usr/bin/env python3
"""[inferred] Exact splice/ABI audit and one guarded pinned-model decode.

No theorem, simulation, source binding, or new ISA form is introduced.
"""
import argparse
from collections import Counter
import json
import os
from pathlib import Path
import struct
import sys

import dscan


def operands(w):
    """[inferred] Extend scan_registers' audit only for our exact SIMD forms."""
    sys.path.insert(0, str(dscan.D))
    import scan_registers
    d, n, m = w & 31, (w >> 5) & 31, (w >> 16) & 31
    def x(r):
        return {f'x{r}'} if r != 31 else set()
    def v(r):
        return {f'v{r}'}
    if w & 0xffc00000 == 0x3dc00000:  # LDR Q unsigned, no writeback.
        return 'ldr.q', {'sp'} if n == 31 else x(n), v(d)
    if w & 0xfff8fc00 == 0x4f00e400:
        return 'movi.16b', set(), v(d)
    for bits, name in [(0x6e208c00, 'cmeq'), (0x6e203400, 'cmhi'),
                       (0x4e201c00, 'and.vec'), (0x4ea01c00, 'orr.vec')]:
        if w & 0xffe0fc00 == bits:
            return name, v(n) | v(m), v(d)
    if w & 0xfff8fc00 == 0x0f088400:
        return 'shrn', v(n), v(d)
    if w & 0xffeffc00 == 0x4e083c00:
        return 'umov.d', v(n), x(d)
    if w & 0x7ffffc00 in (0x5ac00000, 0x5ac01000):
        return 'rbit/clz', x(n), x(d)
    return scan_registers.decode(w)


def ranges(indices):
    result = []
    for i in indices:
        if result and result[-1][1] == i:
            result[-1][1] = i + 1
        else:
            result.append([i, i + 1])
    return result


def audit():
    base = (dscan.RAW / 'shape.bin').read_bytes()
    plans = json.loads((dscan.RAW / 'patches.json').read_text())
    result = {}
    model_words = set()
    for name in dscan.VARIANTS:
        m = json.loads((dscan.RAW / (name + '.json')).read_text())
        data = (dscan.RAW / (name + '.bin')).read_bytes()
        assert len(data) == len(base) == 24420
        assert data[24108:] == base[24108:]
        words = struct.unpack('<6105I', data)
        before = struct.unpack('<6105I', base)
        changed = [i for i, (a, b) in enumerate(zip(before, words)) if a != b]
        patches = plans[name]['patches']
        assert all(any(p['start'] <= 4*i < p['end'] for p in patches) for i in changed)
        assert all(m['codeBitmap'][i] for i in changed)
        reads, writes, forms = Counter(), Counter(), Counter()
        for i, code in enumerate(m['codeBitmap']):
            if not code:
                continue
            form, rd, wr = operands(words[i])
            assert not ((rd | wr) & {'x18', 'x29', 'sp'}), (name, i, rd, wr)
            assert 'x6' not in wr, (name, i)
            assert not ((rd | wr) & {f'v{r}' for r in range(8, 16)}), (name, i)
            reads.update(rd)
            writes.update(wr)
            forms[form] += 1
            # [inferred] New words includes code placed into formerly zero
            # gap slots; unchanged shape words retain the existing evidence.
            if i in changed:
                model_words.add(words[i])
        result[name] = dict(changed_words=len(changed),
            word_ranges_half_open=ranges(changed),
            byte_ranges_half_open=[[4*a, 4*b] for a, b in ranges(changed)],
            code_words=sum(m['codeBitmap']), reads=reads, writes=writes, forms=forms,
            forbidden_accesses=0, callee_saved_vectors='v8-v15 untouched',
            sha256=dscan.sha(dscan.RAW / (name + '.bin')))
        print(f'{name}: {len(changed)} changed words; exact word ranges {ranges(changed)}')
    dscan.write('audit.json', result)
    (dscan.RAW / 'new-words.txt').write_text(''.join(str(w) + '\n' for w in sorted(model_words)))
    print(f'{len(model_words)} distinct new instruction words; ABI checks pass')


def decode():
    # [observed] Reuse warm, byte-matching model dependencies, avoiding any
    # proof package build. Only the small IO decoder below is interpreted.
    shared = Path(os.environ.get('DSCAN_MODEL_ROOT', '/Users/ccheever/projects/laser/validator'))
    pins = {}
    for path in sorted((dscan.ROOT / 'validator/Validator').rglob('*.lean')):
        relative = path.relative_to(dscan.ROOT / 'validator')
        if str(relative).startswith('Validator/Arm64/') or str(relative) == 'Validator/BitVec.lean':
            assert dscan.sha(path) == dscan.sha(shared / relative), relative
            pins[str(relative)] = dscan.sha(path)
    lean = dscan.RAW / 'Decode.lean'
    lean.write_text('''import Validator.Arm64.Decode
def main (args : List String) : IO Unit := do
  let text ← IO.FS.readFile args.head!
  let mut count := 0
  for line in text.splitOn "\\n" do
    unless line.isEmpty do
      let w := BitVec.ofNat 32 line.toNat!
      let some (form, _) := Validator.Arm64.decodeWithForm w
        | throw (IO.userError s!"undecodable new word {line}")
      IO.println s!"{line} {form}"
      count := count + 1
  IO.println s!"{count}/{count} distinct new words decode in pinned ISA"
''')
    try:
        dscan.run(['python3', Path.home() / 'projects/laser-lanes/_orch/lean-guard.py',
                   dscan.RAW / 'decode-model-output.log', 'lean', '--run', lean,
                   dscan.RAW / 'new-words.txt'], 'decode-guard', cwd=dscan.ROOT / 'validator',
                  environment={'LEAN_PATH': str(shared / '.lake/build/lib/lean'),
                               'LAKE_JOBS': '1', 'LEAN_NUM_THREADS': '1'})
    finally:
        # [observed] The older v2 literal checker recursively inventories even
        # ignored .lean files. Keep this temporary IO program as text evidence.
        lean.rename(dscan.RAW / 'Decode.source.txt')
    dscan.write('model-pins.json', pins)
    print((dscan.RAW / 'decode-model-output.log').read_text().splitlines()[-1])


if __name__ == '__main__':
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('action', choices=['audit', 'decode'])
    args = p.parse_args()
    if args.action == 'audit':
        audit()
    else:
        decode()
