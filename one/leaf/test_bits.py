"""Real-leaf bit judge controls; run python3 -B one/leaf/test_bits.py."""
import ctypes
import os
from pathlib import Path
import random
import subprocess
import sys
import tempfile
import unittest

from bitcheck import Diagram, logical_mask, machine, source, validate
from verify import RET, Unsupported, read_symbol

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]


class Bits(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.temp = tempfile.TemporaryDirectory(prefix='laser-real-leaf-')
        cls.folder = Path(cls.temp.name)
        cls.env = dict(os.environ, LASER_CACHE=str(cls.folder / 'cache'))
        cls.object = cls.folder / 'real.o'
        subprocess.run([sys.executable, '-B', str(ROOT / 'r/laser.py'), 'build', str(HERE / 'generic.lsrr'), '--target', 'arm64-macos', '-o', str(cls.object)], check=True, env=cls.env, capture_output=True)

    @classmethod
    def tearDownClass(cls):
        cls.temp.cleanup()

    def test_real_bodies_and_hardware(self):
        lib = self.folder / 'real.dylib'
        subprocess.run(['clang', '-dynamiclib', str(self.object), '-o', str(lib)], check=True, capture_output=True)
        native = ctypes.CDLL(str(lib))
        rng = random.Random(32002)
        cases = [0, 1, 7, 8, 9, (1 << 32) - 1, 1 << 32, (1 << 63), (1 << 64) - 8, (1 << 64) - 1]
        cases += [rng.getrandbits(64) for _ in range(1000)]
        for name in ('align32', 'bucket', 'tag'):
            words = read_symbol(self.object, 'probe_' + name)
            self.assertEqual(validate(HERE / 'generic.lsrr', name, words)[0], 'equivalent')
            fn = getattr(native, 'probe_' + name)
            fn.argtypes = [ctypes.c_uint64]
            fn.restype = ctypes.c_uint64 if name == 'align32' else ctypes.c_uint32
            for x in cases:
                expected = ((x + 31) & ((1 << 64) - 32)) if name == 'align32' else x & (0x3fffffff if name == 'bucket' else 0x7fffffff)
                self.assertEqual(fn(x), expected)

    def test_object_and_source_mutations(self):
        good = read_symbol(self.object, 'probe_align32')
        changed = (good[0] ^ (1 << 10), *good[1:])
        self.assertEqual(validate(HERE / 'generic.lsrr', 'align32', changed)[0], 'different')
        path = self.folder / 'changed.lsrr'
        path.write_text((HERE / 'generic.lsrr').read_text().replace('n +% 31', 'n -% 31'))
        self.assertEqual(validate(path, 'align32', good)[0], 'different')
        changed = (good[0], good[1] ^ (1 << 10), RET)
        try:
            self.assertEqual(validate(HERE / 'generic.lsrr', 'align32', changed)[0], 'different')
        except Unsupported:
            pass

    def test_width_and_abi(self):
        # u32 result defines only w0: RET is valid even with arbitrary upper x0.
        words = read_symbol(self.object, 'probe_bucket')
        self.assertEqual(validate(HERE / 'generic.lsrr', 'bucket', (*words[:-1], 0xf2dfffe0, RET))[0], 'equivalent')
        graph = Diagram()
        zeroed = machine((0x2a0003e0, RET), graph)  # mov w0,w0
        self.assertEqual(zeroed[32:], (0,) * 32)
        self.assertEqual(zeroed[:32], graph.register(0)[:32])
        path = self.folder / 'wide.lsrr'
        path.write_text('pub fn wide(x: u64) -> u64: return x\n')
        self.assertEqual(validate(path, 'wide', (0x2a0003e0, RET))[0], 'different')
        path.write_text('pub fn wide(x: u64) -> u32: return u32(x)\n')
        with self.assertRaises(Unsupported):
            validate(path, 'wide', (RET,))
        path.write_text('pub fn wide(x: u64) -> u64: return u64(u32(x & 0xffffffff)) +% x\n')
        with self.assertRaises(Unsupported):
            validate(path, 'wide', (RET,))

    def test_unknown_state_and_encodings(self):
        fixture = HERE / 'generic.lsrr'
        good = read_symbol(self.object, 'probe_align32')
        self.assertEqual(validate(fixture, 'align32', good)[0], 'equivalent')
        self.assertEqual(validate(fixture, 'align32', (0x8b090000, RET))[0], 'different')
        # A forbidden effect must be rejected even if x0 still computes the right value.
        for word in (0xaa1203e9, 0x2a1203e9, 0x910003e0, 0x910003e9, 0xf9000000, 0x94000000, 0xab010000,
                     0x8b000013, 0x8b000012, RET ^ 32, RET, 0x1240fc00, 0x53208000):
            for words in ((word, RET), (word, *good)):
                with self.subTest(word=hex(word), length=len(words)), self.assertRaises(Unsupported):
                    validate(fixture, 'align32', words)
        with self.assertRaises(Unsupported):
            validate(HERE / 'generic.lsrr', 'align32', read_symbol(self.object, 'probe_align32'), limit=8)
        with self.assertRaises(Unsupported):
            validate(HERE / 'generic.lsrr', 'align32', read_symbol(self.object, 'probe_align32'), work=1)

    def test_diagram_small_exhaustion(self):
        graph = Diagram()
        a = tuple(graph.node(2*i, 0, 1) for i in range(4))
        b = tuple(graph.node(2*i+1, 0, 1) for i in range(4))
        plus, minus = graph.add(a, b), graph.add(a, b, True)
        def evaluate(bits, x, y):
            value = 0
            for i, bit in enumerate(bits):
                while bit >= 2:
                    var, low, high = graph.nodes[bit]
                    bit = high if ((x if var % 2 == 0 else y) >> (var // 2) & 1) else low
                value |= bit << i
            return value
        for x in range(16):
            for y in range(16):
                self.assertEqual(evaluate(plus, x, y), (x + y) & 15)
                self.assertEqual(evaluate(minus, x, y), (x - y) & 15)
        self.assertEqual(graph.bits('xor', a, a), (0,) * 4)
        self.assertEqual(graph.bits('and', a, a), a)
        self.assertEqual(logical_mask(0x927df100, 64), (1 << 64) - 8)

    def test_decoded_words_against_hardware(self):
        cases = [
            ('and64', 'and x0,x0,#0xff00ff00ff00ff00', lambda x: x & 0xff00ff00ff00ff00),
            ('or32', 'orr w0,w0,#0x80000001', lambda x: (x | 0x80000001) & 0xffffffff),
            ('xor64', 'eor x0,x0,#0x3333333333333333', lambda x: x ^ 0x3333333333333333),
            ('extract', 'ubfx x0,x0,#9,#17', lambda x: x >> 9 & 0x1ffff),
            ('wide', 'movk x0,#0x1234,lsl #32', lambda x: (x & ~(0xffff << 32)) | 0x1234 << 32),
            ('negative', 'movn x0,#0x1234,lsl #16', lambda x: (~(0x1234 << 16)) & ((1 << 64)-1)),
            ('shiftadd', 'add x0,x0,x0,lsl #2', lambda x: (x * 5) & ((1 << 64)-1)),
            ('sub32', 'sub w0,w0,#7', lambda x: (x - 7) & 0xffffffff),
        ]
        assembly = '.text\n' + ''.join(f'.globl _{name}\n_{name}:\n{code}\nret\n' for name, code, _ in cases)
        path = self.folder / 'decoded.s'
        path.write_text(assembly)
        obj, lib = path.with_suffix('.o'), path.with_suffix('.dylib')
        subprocess.run(['clang', '-c', str(path), '-o', str(obj)], check=True, capture_output=True)
        subprocess.run(['clang', '-dynamiclib', str(obj), '-o', str(lib)], check=True, capture_output=True)
        native = ctypes.CDLL(str(lib))
        for name, _, expected in cases:
            graph = Diagram()
            bits = machine(read_symbol(obj, name), graph)
            fn = getattr(native, name)
            fn.argtypes, fn.restype = [ctypes.c_uint64], ctypes.c_uint64
            for x in (0, 1, 0xffffffff, 0x123456789abcdef0, (1 << 64)-1):
                got = 0
                for i, bit in enumerate(bits):
                    while bit >= 2:
                        var, low, high = graph.nodes[bit]
                        self.assertEqual(var % 31, 0, 'unexpected scratch dependency')
                        bit = high if x >> (var // 31) & 1 else low
                    got |= bit << i
                self.assertEqual(got, expected(x))
                self.assertEqual(fn(x), got)


if __name__ == '__main__':
    unittest.main()
