"""Opt-in regression experiments; no new project gate."""
import json
import os
import subprocess
import struct
import sys
import tempfile
import unittest
from pathlib import Path

import layout
import machine

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
FLAGS = ['-O3', '-mllvm', '-vectorize-slp=false', '-fno-builtin-memset', '-DNO_SLP']      # rt.h asks for them


class Trials(unittest.TestCase):
    def test_instruction_rejections(self):
        good = (0x8b010000, 0xd65f03c0)  # add x0,x0,x1; ret
        self.assertEqual(machine.inspect(good, 8), 8)
        with self.assertRaisesRegex(ValueError, 'exceed'):
            machine.inspect(good, 4)
        for word in (0xaa0003fe, 0x8b01001e, 0x8b010012, 0x8b01001d, 0xd10043ff, 0xf90003e0, 0xf94003e0, 0x94000000, 0xffffffff, 0x14000000, 0xd61f0000, 0xd503201f):
            with self.subTest(word=hex(word)), self.assertRaises(ValueError):
                machine.inspect((word, good[-1]), 8)
        with self.assertRaises(ValueError):
            machine.inspect((*good, 0xd503201f), 12)

    def test_layout_and_consumer(self):
        pin = json.loads((HERE / 'cell.json').read_text())
        self.assertEqual(layout.check(HERE / 'cell.lsr', 'Cell', pin), pin)
        with self.assertRaisesRegex(ValueError, 'pinned alignment'):
            layout.check(HERE / 'cell.lsr', 'Cell', pin, ['-fpack-struct=1'])
        with tempfile.TemporaryDirectory(prefix='laser-layout-test-') as tmp:
            d = Path(tmp)
            src = (HERE / 'cell.lsr').read_text()
            for name, changed in [
                ('order', src.replace('kind: u8\n\tpad: u8[3]', 'pad: u8[3]\n\tkind: u8')),
                ('width', src.replace('value: u64', 'value: u32')),
                ('narrow_same_layout', src.replace('from, len: u32', 'from: u16\n\tspare: u16\n\tlen: u32')),
            ]:
                f = d / (name + '.lsr')
                f.write_text(changed)
                with self.subTest(name=name), self.assertRaisesRegex(ValueError, 'interpretation differs'):
                    layout.check(f, 'Cell', pin)
            # A false width literal is independently refused even if size/alignment/offset pins agree.
            narrowed = json.loads(json.dumps(pin))
            narrowed['widths']['value'] = 4
            with self.assertRaisesRegex(ValueError, 'interpretation differs'):
                layout.check(HERE / 'cell.lsr', 'Cell', narrowed)
            def run(*args):
                done = subprocess.run(args, capture_output=True, text=True)
                self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
            run(sys.executable, '-B', str(ROOT / 'r/laser.py'), 'build', str(HERE / 'cell.lsr'), '-o', str(d / 'api.c'), '-o', str(d / 'api.h'))
            run('clang', *FLAGS, '-I', str(ROOT / 'r'), '-I', str(d), str(d / 'api.c'), str(HERE / 'caller.c'), '-o', str(d / 'caller'))
            run(str(d / 'caller'))
            run('clang', *FLAGS, '-I', str(ROOT / 'r'), '-c', str(d / 'api.c'), '-o', str(d / 'api.o'))
            self.assertEqual(machine.artifact(d / 'api.o', 'budget_mix', 8), 8)
            raw = (d / 'api.o').read_bytes()
            from verify import read_symbol
            needle = struct.pack('<' + 'I' * 2, *read_symbol(d / 'api.o', 'budget_mix'))
            self.assertEqual(raw.count(needle), 1)
            for word in (0xaa0003fe, 0x8b01001e, 0x8b010012, 0x8b01001d, 0xd10043ff, 0xf90003e0, 0x94000000, 0xffffffff):
                altered = d / 'altered.o'
                altered.write_bytes(raw.replace(needle, struct.pack('<II', word, 0xd65f03c0)))
                with self.subTest(artifact_word=hex(word)), self.assertRaises(ValueError):
                    machine.artifact(altered, 'budget_mix', 8)
            with self.assertRaises(ValueError):
                machine.artifact(d / 'api.o', 'budget_mix', 4)
            with self.assertRaises(ValueError):
                machine.artifact(d / 'api.o', 'missing', 8)
            unsupported = bytearray(raw)
            struct.pack_into('<I', unsupported, 4, 0x01000007)  # Mach-O CPU_TYPE_X86_64.
            (d / 'unsupported.o').write_bytes(unsupported)
            with self.assertRaises(ValueError):
                machine.artifact(d / 'unsupported.o', 'budget_mix', 8)
            (d / 'wrong').write_bytes(b'not an artifact')
            with self.assertRaises(ValueError):
                machine.artifact(d / 'wrong', 'budget_mix', 8)


if __name__ == '__main__':
    with tempfile.TemporaryDirectory(prefix='laser-budgets-cache-') as cache:
        os.environ['LASER_CACHE'] = cache
        unittest.main()
