"""Actual ordinary JSON symbol, bounded CFG/memory and adversarial controls."""
import ctypes
import json
import os
from pathlib import Path
import random
import shutil
import struct
import subprocess
import sys
import tempfile
import unittest

from bitcheck import Diagram
from records import machine, source, validate
from verify import RET, Unsupported, symbol_image

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
SOURCE = ROOT / 'one/json/tuned/json.lsr'


def run(args, env=None):
    done = subprocess.run([str(a) for a in args], env=env, capture_output=True, text=True)
    if done.returncode:
        raise RuntimeError(f'local tool failed: status {done.returncode}; {len(done.stderr.splitlines())} diagnostic lines')
    return done.stdout


class Records(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.temp = tempfile.TemporaryDirectory(prefix='laser-records-')
        cls.folder = Path(cls.temp.name)
        cls.env = dict(os.environ, LASER_CACHE=str(cls.folder / 'cache'))
        cls.object = cls.folder / 'api.o'
        for suffix in ('o', 'c', 'h'):
            args = [sys.executable, '-B', ROOT / 'r/laser.py', 'build', SOURCE, '-o', cls.folder / ('api.' + suffix)]
            if suffix == 'o':
                args += ['--target', 'arm64-macos']
            run(args, cls.env)
        cls.address, cls.words, cls.relocations = symbol_image(cls.object, 'json_root')
        cls.result = validate(SOURCE, 'json_root', cls.object)

    @classmethod
    def tearDownClass(cls):
        cls.temp.cleanup()

    def mutated(self, words, label):
        data = self.object.read_bytes()
        old = struct.pack('<' + 'I' * len(self.words), *self.words)
        at = data.find(old)
        self.assertGreaterEqual(at, 0)
        self.assertEqual(data.find(old, at + 1), -1)
        path = self.folder / (label + '.o')
        path.write_bytes(data[:at] + struct.pack('<' + 'I' * len(words), *words) + data[at + len(old):])
        return path

    def test_ordinary_qualification(self):
        names = run(['nm', '-j', '-U', self.object]).splitlines()
        self.assertIn('_json_root', names)
        r = self.result
        self.assertEqual(r['answer'], 'equivalent')
        self.assertEqual(r['returning_paths'], 2)
        self.assertEqual(len(r['data_branches']), 1)
        self.assertEqual(len(r['pointer_guards']), 1)
        self.assertEqual(len(r['loads']), 2)
        self.assertTrue(all(base == 0 for _, _, _, base in r['loads']))
        self.assertTrue(r['relocation_ranges'])
        for start, width in r['relocation_ranges']:
            self.assertTrue(all(pc in r['unreachable_words'] for pc in range(start // 4, (start + width + 3) // 4)))

    def test_layout_cross_check(self):
        graph = Diagram()
        spec = source(SOURCE, 'json_root', graph)
        shape = spec['shape']
        # The public owner is opaque. Check its extent separately from the
        # ordinary generated C's native field offsets; neither probe supplies
        # the symbolic specification's offsets or expression.
        header = self.folder / 'header_probe.c'
        header.write_text('#include <stdio.h>\n#include "api.h"\nint main(void){printf("%zu %zu\\n",sizeof(Doc),_Alignof(Doc));}\n')
        run(['clang', header, '-o', self.folder / 'header_probe'])
        self.assertEqual([int(x) for x in run([self.folder / 'header_probe']).split()], [shape.size, shape.align])
        from program import cid
        cname = spec['g'].c(spec['g'].params(spec['declaration'])[0][2])
        fields = sorted(spec['fields'])
        ways = ['.'.join(cid(part) if i == 0 else part for i, part in enumerate(field)) for field in fields]
        probe = self.folder / 'type_probe.c'
        expressions = [f'sizeof({cname})', f'_Alignof({cname})'] + [f'offsetof({cname},{way})' for way in ways]
        probe.write_text('#include <stdio.h>\n#include <stddef.h>\n#include "api.c"\nint main(void){printf("' + ' '.join(['%zu'] * len(expressions)) + '\\n",' + ','.join(expressions) + ');}\n')
        run(['clang', '-I', ROOT / 'r', probe, '-o', self.folder / 'type_probe'])
        expected = [shape.size, shape.align] + [shape.fields[f][0] for f in fields]
        self.assertEqual([int(x) for x in run([self.folder / 'type_probe']).split()], expected)

    def test_actual_hardware_valid_documents(self):
        lib = self.folder / 'api.dylib'
        run(['clang', '-dynamiclib', self.object, '-o', lib])
        native = ctypes.CDLL(str(lib))
        shape = self.result
        class Doc(ctypes.Structure):
            _fields_ = [('own', ctypes.c_uint64 * (shape['record_bytes'] // 8))]
        self.assertEqual(ctypes.alignment(Doc), shape['record_alignment'])
        native.json_parse.argtypes, native.json_parse.restype = [ctypes.POINTER(Doc), ctypes.c_void_p, ctypes.c_size_t], ctypes.c_uint32
        native.json_root.argtypes, native.json_root.restype = [ctypes.POINTER(Doc)], ctypes.c_uint32
        native.json_end.argtypes, native.json_end.restype = [ctypes.POINTER(Doc)], None
        native.json_kind.argtypes, native.json_kind.restype = [ctypes.POINTER(Doc), ctypes.c_uint32], ctypes.c_uint32
        d = Doc()
        self.assertEqual(native.json_root(ctypes.byref(d)), 0xffffffff)
        rng = random.Random(35001)
        documents = [None, False, True, 0, '', [], {}, [None, 1], {'x': [1, 2]}]
        documents += [[rng.randrange(100000) for _ in range(rng.randrange(1, 16))] for _ in range(64)]
        for value in documents:
            encoded = json.dumps(value, separators=(',', ':')).encode()
            text = ctypes.create_string_buffer(encoded)
            self.assertEqual(native.json_parse(ctypes.byref(d), text, len(encoded)), 0)
            root = native.json_root(ctypes.byref(d))
            # Independent semantic oracle is the JSON category of the input,
            # through the existing public API, rather than a new public probe.
            category = 0 if value is None else 1 if value is False else 2 if value is True else 3 if isinstance(value, (int,float)) else 4 if isinstance(value,str) else 5 if isinstance(value,list) else 6
            self.assertEqual(native.json_kind(ctypes.byref(d), root), category)
            native.json_end(ctypes.byref(d))
            self.assertEqual(native.json_root(ctypes.byref(d)), 0xffffffff)

    def test_source_changes_fixed_object(self):
        directory = self.folder / 'source'
        shutil.copytree(SOURCE.parent, directory, dirs_exist_ok=True)
        path = directory / 'json.lsr'
        original = path.read_text()
        for old, new in [('d.root if d.nodes.len > 0', 'd.nodes.len if d.nodes.len > 0'), ('d.nodes.len > 0 else NONE', 'd.nodes.len == 0 else NONE')]:
            self.assertIn(old, original)
            path.write_text(original.replace(old, new, 1))
            self.assertEqual(validate(path, 'json_root', self.object)['answer'], 'different')

    def test_concrete_differences(self):
        length_load = next(pc for pc, offset, _, _ in self.result['loads'] if offset != 0)
        root_load = next(pc for pc, offset, _, _ in self.result['loads'] if offset == 0)
        branch = self.result['data_branches'][0]
        cases = []
        changed = list(self.words)
        changed[branch] ^= 1 << 24
        cases.append(('branch_polarity_len0_root1', changed))
        changed = list(self.words)
        changed[root_load] |= 1 << 10
        cases.append(('root_offset_root1_padding0', changed))
        changed = list(self.words)
        changed[root_load] = 0x39400000 | (changed[root_load] & 0x3fffff)
        cases.append(('byte_truncation_root256', changed))
        changed = list(self.words)
        offset = next(offset for pc, offset, _, _ in self.result['loads'] if pc == length_load)
        changed[length_load] = 0xf9400000 | ((offset // 8) << 10) | (self.words[length_load] & 1023)
        changed[branch] |= 1 << 31
        cases.append(('length_plus_capacity_len0_room1', changed))
        for label, words in cases:
            self.assertEqual(validate(SOURCE, 'json_root', self.mutated(words, label))['answer'], 'different', label)

    def test_semantics_preserving_mutations(self):
        length_load = next(pc for pc, offset, _, _ in self.result['loads'] if offset != 0)
        root_load = next(pc for pc, offset, _, _ in self.result['loads'] if offset == 0)
        branch = self.result['data_branches'][0]
        changed = list(self.words)
        changed[length_load] = (changed[length_load] & ~31) | 9
        changed[branch] = (changed[branch] & ~31) | 9
        self.assertEqual(validate(SOURCE, 'json_root', self.mutated(changed, 'renamed'))['answer'], 'equivalent')
        changed = list(self.words)
        changed[root_load] |= 0x40000000  # extra readable bytes do not change defined w0
        self.assertEqual(validate(SOURCE, 'json_root', self.mutated(changed, 'wide_result'))['answer'], 'equivalent')
        changed = list(self.words)
        for offset, width in self.relocations:
            self.assertEqual(width, 4)
            changed[offset // 4] = 0xffffffff
        # The null-only block is excluded by the entry ABI and predecessor
        # condition before any relocated or unknown instruction is read.
        self.assertEqual(validate(SOURCE, 'json_root', self.mutated(changed, 'dead_relocated_bits'))['answer'], 'equivalent')

    def test_rejection_boundaries(self):
        load = next(pc for pc, offset, _, _ in self.result['loads'] if offset == 0)
        branch = self.result['data_branches'][0]
        guard = self.result['pointer_guards'][0]
        controls = []
        for label, pc, value in [('saved_register', load, self.words[load] | 19), ('platform_register', load, self.words[load] | 18), ('store', load, 0xb9000000), ('other_pointer', load, self.words[load] | 1 << 5), ('outside_record', load, (self.words[load] & ~0x3ffc00) | 4095 << 10), ('backward_branch', branch, self.words[branch] & ~0xffffe0), ('null_guard_inverted', guard, self.words[guard] ^ (1 << 24)), ('narrow_pointer_guard', guard, self.words[guard] & ~(1 << 31)), ('flags', load, 0x7100001f)]:
            changed = list(self.words)
            changed[pc] = value
            controls.append((label, changed))
        changed = [w ^ 32 if w == RET else w for w in self.words]
        controls.append(('wrong_return_register', changed))
        for label, words in controls:
            with self.assertRaises(Unsupported, msg=label):
                validate(SOURCE, 'json_root', self.mutated(words, label))
        for kwargs in (dict(nodes=2), dict(work=1), dict(steps=1), dict(paths=1)):
            with self.assertRaises(Unsupported):
                validate(SOURCE, 'json_root', self.object, **kwargs)
        graph = Diagram()
        spec = source(SOURCE, 'json_root', graph)
        with self.assertRaises(Unsupported):
            machine(self.words, ((4,4),), graph, spec['shape'], spec['expected'])

    def test_declared_counterexamples_match_hardware(self):
        # Independently assembled safe negative observer: changed root-field
        # load has a concrete result difference on a valid source record.
        data = list(self.words)
        root_load = next(pc for pc, offset, _, _ in self.result['loads'] if offset == 0)
        data[root_load] |= 1 << 10
        path = self.mutated(data, 'native_changed_offset')
        lib = self.folder / 'changed.dylib'
        run(['clang', '-dynamiclib', path, '-o', lib])
        changed = ctypes.CDLL(str(lib)).json_root
        changed.argtypes, changed.restype = [ctypes.c_void_p], ctypes.c_uint32
        # An in-range single-node representation supplies an independent
        # counterexample; it is not a claim about caller allocation ownership.
        node = ctypes.create_string_buffer(16)
        buffer = ctypes.create_string_buffer(self.result['record_bytes'])
        struct.pack_into('<I', buffer, 0, 256)
        struct.pack_into('<QII', buffer, 16, ctypes.addressof(node), 1, 1)
        self.assertEqual(changed(buffer), 0)
        self.assertNotEqual(changed(buffer), 256)

    def test_narrow_return_abi_is_not_admitted(self):
        for kind in ('u8', 'u16'):
            path = self.folder / ('narrow_' + kind + '.lsr')
            path.write_text(f'record Packet:\n\tvalue, next: {kind}\n\titems: u8[+]\npub fn observe(p: Packet) -> {kind}: return p.value\n')
            obj = path.with_suffix('.o')
            run([sys.executable, '-B', ROOT / 'r/laser.py', 'build', path, '--target', 'arm64-macos', '-o', obj], self.env)
            with self.assertRaises(Unsupported):
                validate(path, 'observe', obj)
            _, words, _ = symbol_image(obj, 'observe')
            changed = list(words)
            wanted = 0x39400000 if kind == 'u8' else 0x79400000
            at = next(i for i, word in enumerate(words) if word & 0xffc00000 == wanted)
            changed[at] = (0x79400000 if kind == 'u8' else 0xb9400000) | (words[at] & 0x3fffff)
            raw = obj.read_bytes()
            old = struct.pack('<' + 'I' * len(words), *words)
            position = raw.find(old)
            self.assertGreaterEqual(position, 0)
            self.assertEqual(raw.find(old, position + 1), -1)
            mutated = path.with_suffix('.bad.o')
            mutated.write_bytes(raw[:position] + struct.pack('<' + 'I' * len(changed), *changed) + raw[position + len(old):])
            # Before narrowing admission this wider load could agree on all
            # low bits while violating the caller's required w0 extension.
            with self.assertRaises(Unsupported):
                validate(path, 'observe', mutated)
        # Native callers rely on the callee's 32-bit extension for narrow
        # returns. Deliberately ABI-invalid targets expose that dependence.
        assembly = self.folder / 'bad_narrow.s'
        assembly.write_text('.text\n.globl _bad8\n_bad8:\nmov w0,#0x100\nret\n.globl _bad16\n_bad16:\nmov w0,#0x10000\nret\n')
        caller = self.folder / 'narrow_caller.c'
        caller.write_text('#include <stdint.h>\nextern uint8_t bad8(void);\nextern uint16_t bad16(void);\nuint32_t take8(void){return bad8();}\nuint32_t take16(void){return bad16();}\n')
        lib = self.folder / 'narrow.dylib'
        run(['clang', '-O3', '-dynamiclib', caller, assembly, '-o', lib])
        native = ctypes.CDLL(str(lib))
        for name, value in (('take8', 0x100), ('take16', 0x10000)):
            fn = getattr(native, name)
            fn.argtypes, fn.restype = [], ctypes.c_uint32
            self.assertEqual(fn(), value)

    def test_full_path_admission_lr_and_exact_budget(self):
        root_load = next(pc for pc, offset, _, _ in self.result['loads'] if offset == 0)
        guard = self.result['pointer_guards'][0]
        branch = self.result['data_branches'][0]
        displacement = (self.words[branch] >> 5 & 0x7ffff)
        empty_path = branch + ((displacement ^ (1 << 18)) - (1 << 18))
        changed = list(self.words)
        changed[root_load] |= 1 << 10
        for target_first in (False, True):
            graph = Diagram()
            spec = source(SOURCE, 'json_root', graph)
            with self.assertRaises(Unsupported):
                machine(changed, (*self.relocations, (empty_path * 4, 4)), graph, spec['shape'], spec['expected'], target_first=target_first)
        changed = list(self.words)
        changed[guard] = (changed[guard] & ~31) | 30
        with self.assertRaises(Unsupported):
            validate(SOURCE, 'json_root', self.mutated(changed, 'lr_condition'))
        # Remove the null guard without changing valid-record behavior. There
        # are exactly two data paths and no queued infeasible null successor.
        changed = list(self.words)
        changed[guard] = 0xd2800008
        path = self.mutated(changed, 'guard_free')
        self.assertEqual(validate(SOURCE, 'json_root', path)['answer'], 'equivalent')
        with self.assertRaises(Unsupported):
            validate(SOURCE, 'json_root', path, paths=1)


if __name__ == '__main__':
    unittest.main()
