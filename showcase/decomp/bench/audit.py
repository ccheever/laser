#!/usr/bin/env python3
"""[inferred] Cheap exact-word probes against the byte-matching warm pinned decoder.

No lake, builds, proofs or network. This probes instruction forms, not an image theorem.
"""
import hashlib
import json
import os
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[3]
HERE = ROOT/'showcase/decomp'
RAW = HERE/'bench/raw/audit'
MODEL = Path(os.environ.get('DECOMP_MODEL_ROOT', '/Users/ccheever/projects/laser/validator'))
PIN = (ROOT/'validator/lean-toolchain').read_text().strip()
LEAN = Path(os.environ.get('DECOMP_LEAN', str(Path.home()/'.elan/toolchains'/PIN.replace('/', '--').replace(':', '---')/'bin/lean')))
PROBES = [
    ('strb.immediate', 'strb w0, [x3]', True),
    ('strb.register', 'strb w0, [x3, x4]', True),
    ('strb.post', 'strb w0, [x3], #1', True),
    ('sturb', 'sturb w0, [x3, #-1]', False),
    ('ldr.x', 'ldr x0, [x1]', True),
    ('str.x', 'str x0, [x3]', True),
    ('ldp.x', 'ldp x0, x1, [x2]', True),
    ('stp.x', 'stp x0, x1, [x3]', True),
    ('ldp.x.post', 'ldp x0, x1, [x2], #16', True),
    ('stp.x.post', 'stp x0, x1, [x3], #16', True),
    ('ldr.q', 'ldr q0, [x1]', True),
    ('str.q', 'str q0, [x3]', True),
    ('ldr.q.post', 'ldr q0, [x1], #16', True),
    ('str.q.post', 'str q0, [x3], #16', True),
    ('ldur.q', 'ldur q0, [x1, #-1]', False),
    ('stur.q', 'stur q0, [x3, #-1]', False),
    ('ldp.q', 'ldp q0, q1, [x2]', False),
    ('stp.q', 'stp q0, q1, [x3]', False),
    ('ld1.single', 'ld1 {v0.16b}, [x1]', True),
    ('st1.single', 'st1 {v0.16b}, [x3]', True),
    ('ld1.post', 'ld1 {v0.16b}, [x1], #16', True),
    ('st1.post', 'st1 {v0.16b}, [x3], #16', False),
    ('dup.byte', 'dup v0.16b, w1', True),
    ('dup.half', 'dup v0.8h, w1', False),
    ('dup.word', 'dup v0.4s, w1', False),
    ('dup.double', 'dup v0.2d, x1', False),
    ('ins.double0', 'ins v0.d[0], x1', True),
    ('ins.double1', 'ins v0.d[1], x1', True),
    ('ld1r.byte', 'ld1r {v0.16b}, [x1]', False),
    ('ld1r.half', 'ld1r {v0.8h}, [x1]', False),
    ('ld1r.word', 'ld1r {v0.4s}, [x1]', False),
    ('ext.byte', 'ext v0.16b, v1.16b, v2.16b, #1', True),
    ('tbl.byte', 'tbl v0.16b, {v1.16b}, v2.16b', True),
]


def run(args, **kw):
    return subprocess.check_output([str(a) for a in args], text=True, **kw)


def main():
    assert LEAN.is_file(), f'cached pinned Lean binary missing: {LEAN}; do not install/download'
    RAW.mkdir(parents=True, exist_ok=True)
    pins = {}
    paths = sorted((ROOT/'validator/Validator/Arm64').glob('*.lean')) + [ROOT/'validator/Validator/Core.lean']
    for path in paths:
        relative = path.relative_to(ROOT/'validator')
        value = hashlib.sha256(path.read_bytes()).hexdigest()
        assert value == hashlib.sha256((MODEL/relative).read_bytes()).hexdigest(), relative
        pins[str(relative)] = value
    source = RAW/'probes.s'
    source.write_text('.text\n'+''.join(asm+'\n' for _, asm, _ in PROBES))
    obj = RAW/'probes.o'
    run(['clang', '-c', source, '-o', obj])
    lines = run(['otool', '-s', '__TEXT', '__text', obj]).splitlines()[2:]
    words = [int(word, 16) for line in lines for word in line.split()[1:]]
    assert len(words) == len(PROBES)
    wordfile = RAW/'words.txt'
    wordfile.write_text(''.join(str(word)+'\n' for word in words))
    lean = RAW/'Probe.lean'
    lean.write_text(r'''import Validator.Arm64.Decode
def main (args : List String) : IO Unit := do
  let text ← IO.FS.readFile args.head!
  for line in text.splitOn "\n" do
    unless line.isEmpty do
      let result := Validator.Arm64.decodeWithForm (BitVec.ofNat 32 line.toNat!)
      IO.println s!"{line}|{result.map Prod.fst |>.getD "missing"}"
''')
    try:
        output = run([LEAN, '--run', lean, wordfile], cwd=ROOT/'validator',
                     env={**os.environ, 'LEAN_PATH': str(MODEL/'.lake/build/lib/lean'), 'LEAN_NUM_THREADS': '1'})
    finally:
        lean.rename(RAW/'Probe.source.txt')
    rows = []
    assert len(PROBES) == len(output.splitlines())
    for (name, asm, expected), line in zip(PROBES, output.splitlines()):
        word, form = line.split('|')
        row = dict(name=name, assembly=asm, word=f'{int(word):08x}', decoded=form!='missing', form=form)
        rows.append(row)
        assert row['decoded'] == expected, row
    report = dict(status='observed, exact-word decoder probes only; no proof', lean_toolchain=PIN, model_pins=pins, probes=rows)
    (HERE/'bench/recorded/model-audit.json').write_text(json.dumps(report, indent=2)+'\n')
    print(f'{sum(r["decoded"] for r in rows)}/{len(rows)} forms accepted; all expected outcomes agree')


if __name__ == '__main__':
    main()
