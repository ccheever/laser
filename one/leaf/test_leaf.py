"""Run with python3 -B one/leaf/test_leaf.py on an ARM64 Mac."""
import ctypes
from pathlib import Path
import os
import random
import struct
import subprocess
import sys
import tempfile
import unittest

from emit import assembly, emit
from verify import MASK, RET, Unsupported, admit_declaration, form, machine, read_symbol, source, validate

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]


def run(*args, env=None):
    return subprocess.run([str(a) for a in args], check=True, capture_output=True, text=True, env=env)


class Leaf(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.temp = tempfile.TemporaryDirectory(prefix='laser-leaf-')
        cls.folder = Path(cls.temp.name)
        cls.env = dict(os.environ, LASER_CACHE=str(cls.folder / 'cache'))
        for name in ('plain', 'raw'):
            run(sys.executable, '-B', ROOT / 'r/laser.py', 'build', HERE / f'{name}.lsrr', '--target', 'arm64-macos', '-o', cls.folder / f'{name}.o', env=cls.env)
        cls.mix = source(HERE / 'plain.lsrr', 'mix')
        cls.delta = source(HERE / 'plain.lsrr', 'delta')

    @classmethod
    def tearDownClass(cls):
        cls.temp.cleanup()

    def test_actual_compiler_and_raw_words(self):
        for spec, object_ in ((self.mix, 'plain'), (self.delta, 'plain'), (self.mix, 'raw')):
            self.assertEqual(validate(spec, read_symbol(self.folder / f'{object_}.o', spec.name)), 'equivalent')
        dump = run('otool', '-tv', self.folder / 'plain.o').stdout
        self.assertIn('sub', dump)
        self.assertIn('ret', dump)

    def test_source_operator_holding_words_fixed(self):
        text = (HERE / 'plain.lsrr').read_text().replace('a +% b', 'a -% b')
        path = self.folder / 'changed.lsrr'
        path.write_text(text)
        self.assertEqual(validate(source(path, 'mix'), read_symbol(self.folder / 'plain.o', 'mix')), 'different')

    def test_mutations(self):
        good = list(read_symbol(self.folder / 'plain.o', 'mix'))
        mutations = [
            [good[0] ^ 0x40000000, *good[1:]],  # add -> sub
            [(good[0] & ~(31 << 16)) | 2 << 16, *good[1:]],  # wrong argument
            [good[0], good[1] ^ (1 << 10), RET],  # wrong immediate
            [good[0] | 19, *good[1:]],  # saved register
            [good[0] | 18, *good[1:]],  # platform register
            [*good[:-1], RET ^ (1 << 5)],  # wrong return register
            [0x8b090000, RET],  # uninitialized scratch contributes
            [0x910003e0, RET],  # SP read
            [0xf9000000, RET],  # memory write
            [0x94000000, RET],  # call
            [0xab010000, RET],  # flags write
            [0x0b010000, RET],  # 32-bit operation
            [RET, RET],  # early return
            [*good, 0xd503201f],  # no ignored padding
        ]
        for words in mutations:
            try:
                self.assertEqual(validate(self.mix, words), 'different', words)
            except Unsupported:
                pass
        # A different valid encoding is accepted only through its modeled
        # meaning, never by sharing an emitter's expected-word table.
        self.assertEqual(validate(self.mix, (0xd1001c29, 0x8b000120, RET)), 'equivalent')

    def test_source_rejection(self):
        for typ, body in [('u32', 'a +% b'), ('i64', 'a +% b'), ('f64', 'a + b'), ('u64', 'a + b'), ('u64', 'a *% b'), ('u64', 'a / b')]:
            p = self.folder / 'no.lsrr'
            p.write_text(f'pub fn no(a, b: {typ}) -> {typ}:\n\treturn {body}\n')
            with self.assertRaises(Unsupported):
                source(p, 'no')
        for text in ('pub fn no(a: u64) -> u64:\n\tif a == 0: return 0\n\treturn a\n',
                     'pub fn no(a: u64) -> u64:\n\treturn unknown\n',
                     'pub fn no(a: u64) -> u64:\n    return a\n',
                     'pub fn no(a: u64) -> u64:\n\treturn (4294967295 +% 1) +% a\n',
                     'pub fn no(a: u64) -> u64:\n\treturn u64(u32(4294967295) +% u32(1)) +% a\n'):
            p.write_text(text)
            with self.assertRaises(Unsupported):
                source(p, 'no')

    def test_object_rejection(self):
        for data in (b'', b'not Mach-O', (self.folder / 'plain.o').read_bytes()[:80]):
            p = self.folder / 'bad.o'
            p.write_bytes(data)
            with self.assertRaises((ValueError, struct.error)):
                read_symbol(p, 'mix')
        with self.assertRaises(Unsupported):
            read_symbol(self.folder / 'plain.o', 'mi')
        original = (self.folder / 'plain.o').read_bytes()
        zero = bytearray(original)
        section = zero.index(b'__text' + bytes(10) + b'__TEXT' + bytes(10))
        zero[section + 64] = 1  # S_ZEROFILL while preserving the instruction attribute.
        p = self.folder / 'zerofill.o'
        p.write_bytes(zero)
        with self.assertRaisesRegex(Unsupported, 'file-backed'):
            read_symbol(p, 'mix')
        first = struct.pack('<I', read_symbol(self.folder / 'plain.o', 'mix')[0])
        where = original.index(first)
        changed = bytearray(original)
        changed[where:where + 4] = struct.pack('<I', struct.unpack('<I', first)[0] ^ 0x40000000)
        p = self.folder / 'changed.o'
        p.write_bytes(changed)
        self.assertEqual(validate(self.mix, read_symbol(p, 'mix')), 'different')
        changed = bytearray(original)
        struct.pack_into('<I', changed, 4, 0x1000007)
        p.write_bytes(changed)
        with self.assertRaises(Unsupported):
            read_symbol(p, 'mix')
        p = self.folder / 'reloc.s'
        p.write_text('.text\n.globl _prior\n_prior:\nret\n.globl _reloc\n_reloc:\nbl _external\nret\n')
        run('clang', '-c', p, '-o', self.folder / 'reloc.o')
        with self.assertRaises(Unsupported):
            read_symbol(self.folder / 'reloc.o', 'reloc')
        data = bytearray((self.folder / 'reloc.o').read_bytes())
        at = 32
        for _ in range(struct.unpack_from('<I', data, 16)[0]):
            cmd, size = struct.unpack_from('<II', data, at)
            if cmd == 0x19:
                section = at + 72
                for _ in range(struct.unpack_from('<I', data, at + 64)[0]):
                    reloff, nreloc = struct.unpack_from('<II', data, section + 56)
                    if nreloc:
                        info = struct.unpack_from('<I', data, reloff + 4)[0]
                        # Relocation starts in prior but its eight-byte range
                        # crosses the exact selected function's boundary.
                        struct.pack_into('<II', data, reloff, 0, (info & ~(3 << 25)) | 3 << 25)
                    section += 80
            at += size
        (self.folder / 'overlap.o').write_bytes(data)
        with self.assertRaises(Unsupported):
            read_symbol(self.folder / 'overlap.o', 'reloc')

    def test_decoder_constants_and_shift(self):
        # Handwritten specifications do not use the parser or direct emitter.
        self.assertEqual(machine((0x8b010000, 0xd1001c00, RET)), (1, 1, *([0] * 29), MASK - 6))
        self.assertEqual(machine((0xcb010000, 0x8b020000, RET)), (1, MASK, 1, *([0] * 28), 0))
        self.assertEqual(machine((0x8b010400, RET)), (1, 2, *([0] * 29), 0))
        self.assertEqual(machine((0xd2800020, 0xf2a00040, RET)), form(value=0x20001))
        self.assertEqual(machine((0x92800000, RET)), form(value=MASK))
        with self.assertRaises(Unsupported):
            machine((0xf2800020, RET))

    def test_static_emission_and_native_execution(self):
        native = []
        for tag in ('plain', 'raw'):
            lib = self.folder / f'{tag}.dylib'
            run('clang', '-dynamiclib', self.folder / f'{tag}.o', '-o', lib)
            native.append(ctypes.CDLL(str(lib)))
        specs = (self.mix, self.delta)
        direct = []
        for spec in specs:
            path = self.folder / f'{spec.name}.s'
            path.write_text(assembly(spec.name, emit(spec)))
            object_ = path.with_suffix('.o')
            run('clang', '-c', path, '-o', object_)
            self.assertEqual(validate(spec, read_symbol(object_, spec.name)), 'equivalent')
            lib = path.with_suffix('.dylib')
            run('clang', '-dynamiclib', object_, '-o', lib)
            direct.append(ctypes.CDLL(str(lib)))
        funcs = [native[0].mix, native[0].delta, native[1].caller, direct[0].mix, direct[1].delta]
        for fn, n in zip(funcs, (2, 3, 2, 2, 3)):
            fn.argtypes, fn.restype = [ctypes.c_uint64] * n, ctypes.c_uint64
        rng = random.Random(311008)
        cases = [(a, b, c) for a in (0, 1, MASK, 1 << 63) for b in (0, 1, MASK, 1 << 63) for c in (0, 1, MASK, 1 << 63)]
        cases += [tuple(rng.getrandbits(64) for _ in range(3)) for _ in range(1000)]
        for a, b, c in cases:
            expected = ((a + b - 7) & MASK, (a - b + c) & MASK)
            self.assertEqual([funcs[0](a,b), funcs[2](a,b), funcs[3](a,b)], [expected[0]] * 3)
            self.assertEqual([funcs[1](a,b,c), funcs[4](a,b,c)], [expected[1]] * 2)


if __name__ == '__main__':
    unittest.main()
