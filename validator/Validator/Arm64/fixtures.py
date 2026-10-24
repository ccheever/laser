#!/usr/bin/env python3
"""[observed] Assemble independent expected Instr cases with Apple's clang/otool.
Run from validator/: python3 Validator/Arm64/fixtures.py [--check].
[inferred] Expected terms are specified here, never obtained from the decoder.
"""
import pathlib
import re
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent
cases = []


def add(asm, expected):
    cases.append((asm, expected))


def bv(n):
    return f'(BitVec.ofInt 64 ({n}))' if n < 0 else str(n)


for d, n, m in [(0, 1, 2), (25, 26, 27)]:
    for size, suffix, dest, scale in [('b', 'b', 'w', 0), ('h', 'h', 'w', 1),
                                      ('w', '', 'w', 2), ('x', '', 'x', 3), ('q', '', 'q', 4)]:
        for load, mnemonic in [(True, 'ldr'), (False, 'str')]:
            prefix = f'{mnemonic}{suffix} {dest}{d}, '
            ctor = f'.memory {str(load).lower()} .{size} {d} {n}'
            add(prefix + f'[x{n}, #{3 << scale}]', f'{ctor} (.offset {3 << scale})')
            for ext, spelling, src in [('uxtx', 'lsl', 'x'), ('uxtw', 'uxtw', 'w'), ('sxtw', 'sxtw', 'w')]:
                for amount in sorted(set([0, scale])):
                    add(prefix + f'[x{n}, {src}{m}, {spelling} #{amount}]',
                        f'{ctor} (.reg {m} .{ext} {amount})')
            for mode, asm in [('pre', f'[x{n}, #-7]!'), ('post', f'[x{n}], #9')]:
                imm = -7 if mode == 'pre' else 9
                add(prefix + asm, f'{ctor} (.{mode} {bv(imm)})')
    for size, mn, dest in [('b', 'ldurb', 'w'), ('w', 'ldur', 'w'), ('x', 'ldur', 'x'),
                            ('w', 'stur', 'w'), ('x', 'stur', 'x')]:
        add(f'{mn} {dest}{d}, [x{n}, #-13]',
            f'.memory {str(mn.startswith("ld")).lower()} .{size} {d} {n} (.offset {bv(-13)})')
    for width, dest, scale in [('w32', 'w', 2), ('x64', 'x', 3)]:
        for load, mn in [(True, 'ldp'), (False, 'stp')]:
            for mode in ['offset', 'pre', 'post']:
                imm = -3 << scale
                addr = f'[x{n}, #{imm}]' + ('!' if mode == 'pre' else '')
                if mode == 'post':
                    addr = f'[x{n}], #{imm}'
                add(f'{mn} {dest}{d}, {dest}{m}, {addr}',
                    f'.pair {str(load).lower()} .{width} {d} {m} {n} (.{mode} {bv(imm)})')
    for vec, dest in [(False, 'x'), (True, 'q')]:
        add(f'ldr {dest}{d}, .+12', f'.literal {str(vec).lower()} {d} 12')
    add(f'ld1 {{v{d}.16b}}, [x{n}]', f'.memory true .q {d} {n} (.offset 0)')
    add(f'ld1 {{v{d}.16b}}, [x{n}], #16', f'.memory true .q {d} {n} (.post 16)')
    add(f'st1 {{v{d}.16b}}, [x{n}]', f'.memory false .q {d} {n} (.offset 0)')
    for width, r in [('w32', 'w'), ('x64', 'x')]:
        for mn in ['add', 'adds', 'sub', 'subs']:
            ctor = f'.addSub .{width} {str(mn.startswith("sub")).lower()} {str(mn.endswith("s")).lower()} {d} {n}'
            for amount in [0, 12]:
                add(f'{mn} {r}{d}, {r}{n}, #291, lsl #{amount}', f'{ctor} (.imm {291 << amount})')
            for sh in ['lsl', 'lsr', 'asr']:
                add(f'{mn} {r}{d}, {r}{n}, {r}{m}, {sh} #7', f'{ctor} (.shifted {m} .{sh} 7)')
            for ext in ['uxtb', 'uxth', 'uxtw', 'sxtb', 'sxth', 'sxtw'] + (['uxtx', 'sxtx'] if r == 'x' else []):
                src = 'x' if ext.endswith('x') else 'w'
                add(f'{mn} {r}{d}, {r}{n}, {src}{m}, {ext} #3', f'{ctor} (.extended {m} .{ext} 3)')
        for mn in ['and', 'ands', 'orr', 'eor', 'bic', 'orn']:
            op = {'bic': 'and', 'orn': 'orr'}.get(mn, mn)
            for sh in ['lsl', 'lsr', 'asr', 'ror']:
                add(f'{mn} {r}{d}, {r}{n}, {r}{m}, {sh} #7',
                    f'.logical .{width} .{op} {str(mn in ["bic", "orn"]).lower()} {d} {n} (.shifted {m} .{sh} 7)')
        for mn in ['and', 'ands', 'orr', 'eor']:
            for imm in [0x00ff00ff if r == 'w' else 0x00ff00ff00ff00ff, 0x80000001 if r == 'w' else 0x8000000000000001]:
                add(f'{mn} {r}{d}, {r}{n}, #{imm}', f'.logical .{width} .{mn} false {d} {n} (.imm {imm})')
        for mn in ['movz', 'movn', 'movk']:
            for sh in ([0, 16] if r == 'w' else [0, 16, 32, 48]):
                add(f'{mn} {r}{d}, #4660, lsl #{sh}', f'.moveWide .{width} .{mn} {d} 4660 {sh}')
        for mn in ['ubfm', 'sbfm']:
            for immr, imms in [(3, 17), (23, 7)]:
                add(f'{mn} {r}{d}, {r}{n}, #{immr}, #{imms}',
                    f'.bitfield .{width} {str(mn == "sbfm").lower()} {d} {n} {immr} {imms}')
        bits = 32 if r == 'w' else 64
        for mn, signed, lo, hi, spelling in [
            ('lsl', False, bits-7, bits-8, '#7'),
            ('lsr', False, 7, bits-1, '#7'), ('asr', True, 7, bits-1, '#7'),
            ('ubfx', False, 5, 12, '#5, #8')]:
            add(f'{mn} {r}{d}, {r}{n}, {spelling}',
                f'.bitfield .{width} {str(signed).lower()} {d} {n} {lo} {hi}')
        if r == 'w':
            for mn, hi in [('uxtb', 7), ('uxth', 15)]:
                add(f'{mn} w{d}, w{n}', f'.bitfield .w32 false {d} {n} 0 {hi}')
        for mn, op in [('lslv', 'lsl'), ('lsrv', 'lsr'), ('asrv', 'asr')]:
            add(f'{mn} {r}{d}, {r}{n}, {r}{m}', f'.shiftVar .{width} .{op} {d} {n} {m}')
        for mn in ['madd', 'msub']:
            add(f'{mn} {r}{d}, {r}{n}, {r}{m}, {r}15', f'.multiply .{width} {str(mn == "msub").lower()} {d} {n} {m} 15')
        for mn in ['cbz', 'cbnz']:
            add(f'{mn} {r}{d}, .-12', f'.compareBranch .{width} {str(mn == "cbnz").lower()} {d} {bv(-12)}')
        for mn in ['ccmp', 'ccmn']:
            for rhs, expected in [(f'{r}{m}', f'(.shifted {m} .lsl 0)'), ('#19', '(.imm 19)')]:
                add(f'{mn} {r}{n}, {rhs}, #10, ge', f'.condCompare .{width} {str(mn == "ccmp").lower()} {n} {expected} 10 10')
        for mn in ['csel', 'csinc', 'csinv', 'csneg']:
            add(f'{mn} {r}{d}, {r}{n}, {r}{m}, lt', f'.select .{width} .{mn} {d} {n} {m} 11')
        for mn in ['rbit', 'clz', 'rev']:
            add(f'{mn} {r}{d}, {r}{n}', f'.bit .{width} .{mn} {d} {n}')
    add(f'adr x{d}, .+12', f'.adr false {d} 12')
    # [inferred] No relocation: ADRP's PC-relative immediate is emitted explicitly by the assembler.
    add(f'adrp x{d}, 0x3000', f'.adr true {d} 12288')
    for mn in ['b', 'bl']:
        off = -12 if d == 0 else 20
        add(f'{mn} .{off:+}', f'.branch {str(mn == "bl").lower()} {bv(off)}')
    for cond, name in enumerate(['eq', 'ne', 'cs', 'cc', 'mi', 'pl', 'vs', 'vc', 'hi', 'ls', 'ge', 'lt', 'gt', 'le', 'al', 'nv']):
        off = 12 if d == 0 else -20
        add(f'b.{name} .{off:+}', f'.branchCond {cond} {bv(off)}')
    for mn in ['tbz', 'tbnz']:
        for bit in [0, 31, 32, 63]:
            add(f'{mn} x{d}, #{bit}, .+12', f'.testBranch {str(mn == "tbnz").lower()} {d} {bit} 12')
    for mn in ['br', 'ret']:
        add(f'{mn} x{n}', f'.branchReg {n} {str(mn == "ret").lower()}')
    for imm in [0, 1, 90, 165, 255]:
        add(f'movi v{d}.16b, #{imm}', f'.vecMovi {d} {imm} false')
    add(f'movi d{d}, #0', f'.vecMovi {d} 0 true')
    add(f'dup v{d}.16b, w{n}', f'.vecDup {d} {n} none')
    for i in [0, 15]:
        add(f'dup v{d}.16b, v{n}.b[{i}]', f'.vecDup {d} {n} (some {i})')
    add(f'tbl v{d}.16b, {{v{n}.16b}}, v{m}.16b', f'.vecTbl {d} {n} {m}')
    for mn, op in [('cmeq', 'eq'), ('cmhi', 'hi'), ('cmhs', 'hs')]:
        add(f'{mn} v{d}.16b, v{n}.16b, v{m}.16b', f'.vecCompare .{op} {d} {n} (some {m})')
    add(f'cmeq v{d}.16b, v{n}.16b, #0', f'.vecCompare .eq {d} {n} none')
    for mn in ['and', 'orr', 'eor', 'bic', 'orn']:
        add(f'{mn} v{d}.16b, v{n}.16b, v{m}.16b', f'.vecLogical .{mn} {d} {n} {m}')
    add(f'not v{d}.16b, v{n}.16b', f'.vecLogical .not {d} {n} 0')
    for mn in ['ushr', 'shl']:
        for bits, arrangement in [(8, '16b'), (16, '8h')]:
            for amount in ([1, bits] if mn == 'ushr' else [0, bits-1]):
                add(f'{mn} v{d}.{arrangement}, v{n}.{arrangement}, #{amount}',
                    f'.vecShift {str(mn == "shl").lower()} {bits} {d} {n} {amount}')
    for amount in range(1, 9):
        add(f'shrn v{d}.8b, v{n}.8h, #{amount}', f'.vecShrn {d} {n} {amount}')
    for mn, op in [('addv', 'add'), ('umaxv', 'umax'), ('uminv', 'umin')]:
        add(f'{mn} b{d}, v{n}.16b', f'.vecReduce .{op} {d} {n}')
    for bits, r, elt, width, indexes in [(8, 'w', 'b', 'w32', [0, 15]), (64, 'x', 'd', 'x64', [0, 1])]:
        for i in indexes:
            add(f'umov {r}{d}, v{n}.{elt}[{i}]', f'.vecToGP .{width} {bits} {d} {n} {i}')
    for bits, r, elt, width in [(32, 'w', 's', 'w32'), (64, 'x', 'd', 'x64')]:
        add(f'fmov {r}{d}, {elt}{n}', f'.vecToGP .{width} {bits} {d} {n} 0')
    for bits, r, elt in [(8, 'w', 'b'), (32, 'w', 's'), (64, 'x', 'd')]:
        for i in [0, 128//bits-1]:
            add(f'ins v{d}.{elt}[{i}], {r}{n}', f'.vecIns {bits} {d} {n} {i}')
    for off in [0, 15]:
        add(f'ext v{d}.16b, v{n}.16b, v{m}.16b, #{off}', f'.vecExt {d} {n} {m} {off}')

# [inferred] SP and ZR are encoded with the same number but distinguished by each instruction.
for asm, expected in [
    ('add sp, sp, #16', '.addSub .x64 false false 31 31 (.imm 16)'),
    ('add wsp, wsp, #16', '.addSub .w32 false false 31 31 (.imm 16)'),
    ('subs xzr, sp, #16', '.addSub .x64 true true 31 31 (.imm 16)'),
    ('adds wzr, wsp, #16', '.addSub .w32 false true 31 31 (.imm 16)'),
    ('add xzr, xzr, xzr', '.addSub .x64 false false 31 31 (.shifted 31 .lsl 0)'),
    ('orr sp, xzr, #255', '.logical .x64 .orr false 31 31 (.imm 255)'),
    ('ldr xzr, [sp, #8]', '.memory true .x 31 31 (.offset 8)'),
    ('str wzr, [sp, #-4]!', '.memory false .w 31 31 (.pre (BitVec.ofInt 64 (-4)))'),
]:
    add(asm, expected)

# [inferred] Nearby, valid architectural instructions outside the requested subset must refuse.
rejects = [
    'nop', 'svc #0', 'brk #1', 'hlt #0', 'blr x1', 'eon x0, x1, x2', 'bics w0, w1, w2',
    'rorv x0, x1, x2', 'rev16 x0, x1', 'rev32 x0, x1',
    'ldursb x0, [x1]', 'ldurh w0, [x1]', 'sturb w0, [x1]', 'ldur q0, [x1]', 'stur q0, [x1]',
    'ldrsb x0, [x1]', 'ldrsh w0, [x1]', 'ldrsw x0, [x1]', 'ldrsw x0, .+8',
    'ldpsw x0, x2, [x1]', 'ldnp x0, x2, [x1]', 'stnp w0, w2, [x1]',
    'ldr x0, [x1, x2, sxtx #3]', 'ldtr x0, [x1]', 'prfm pldl1keep, [x1]',
    'ld1 {v0.16b}, [x1], x2', 'st1 {v0.16b}, [x1], #16', 'ld1 {v0.8b}, [x1]',
    'ld1 {v0.16b, v1.16b}, [x1]', 'ld2 {v0.16b, v1.16b}, [x1]',
    'and v0.8b, v1.8b, v2.8b', 'cmeq v0.8h, v1.8h, v2.8h', 'cmgt v0.16b, v1.16b, v2.16b',
    'tbl v0.16b, {v1.16b, v2.16b}, v3.16b', 'tbx v0.16b, {v1.16b}, v2.16b',
    'dup v0.8h, w1', 'dup v0.16b, v1.b[1]', 'movi v0.8b, #1', 'movi v0.4s, #1',
    'movi d0, #255', 'ushr v0.4s, v1.4s, #1', 'shl v0.8b, v1.8b, #1',
    'shrn2 v0.16b, v1.8h, #1', 'addv h0, v1.8h', 'umov w0, v1.h[0]', 'umov w0, v1.s[0]',
    'smov x0, v1.b[0]', 'ins v0.h[0], w1', 'fmov d0, x1', 'ext v0.8b, v1.8b, v2.8b, #1',
]
# [inferred] DUP B[1] is supported: retain it as a positive guard on the adjacent rejection cases.
rejects.remove('dup v0.16b, v1.b[1]')
add('dup v0.16b, v1.b[1]', '.vecDup 0 1 (some 1)')

with tempfile.TemporaryDirectory(prefix='sc-isa-') as tmp:
    src, obj = pathlib.Path(tmp)/'cases.s', pathlib.Path(tmp)/'cases.o'
    src.write_text('.text\n' + '\n'.join([asm for asm, _ in cases] + rejects) + '\n')
    subprocess.run(['clang', '-c', '-target', 'arm64-apple-macos', str(src), '-o', str(obj)], check=True)
    raw = subprocess.check_output(['otool', '-t', str(obj)], text=True)
    words = [int(word, 16) for line in raw.splitlines() if re.match(r'^[0-9a-f]{16}\s', line)
             for word in line.split()[1:]]
    if len(words) != len(cases) + len(rejects):
        raise RuntimeError(f'{len(words)} words for {len(cases)} cases')
    # [inferred] All local-relative immediates must be resolved in the encoded words, not relocation records.
    relocs = subprocess.check_output(['otool', '-r', str(obj)], text=True)
    if 'Relocation information' in relocs:
        raise RuntimeError('unexpected relocation in fixtures: ' + relocs)

# [inferred] Register-free branches must have two distinct words too, not duplicated fixtures.
forms = {}
for (asm, _), word in zip(cases, words):
    forms.setdefault(asm.split()[0], set()).add(word)
for form, encodings in forms.items():
    if len(encodings) < 2:
        raise RuntimeError(f'{form}: fewer than two distinct encodings')

out = ['import Validator.Arm64.Types', '', 'namespace Validator.Arm64.Tests', '',
       '-- [observed] Generated by fixtures.py using clang -c -target arm64-apple-macos and otool -t.',
       '-- [inferred] Expected Instr terms are independent fixture specifications, not decoder snapshots.',
       'def decodeCases : List (String × BitVec 32 × Instr) := [']
for idx, ((asm, expected), word) in enumerate(zip(cases, words)):
    comma = ',' if idx + 1 < len(cases) else ''
    out.append(f'  ("{asm}", 0x{word:08x}, {expected}){comma}')
out += [']', '', 'def rejectCases : List (String × BitVec 32) := [']
for idx, (asm, word) in enumerate(zip(rejects, words[len(cases):])):
    comma = ',' if idx + 1 < len(rejects) else ''
    out.append(f'  ("{asm}", 0x{word:08x}){comma}')
# [inferred] Reserved sf/N/shift fields and constrained-unpredictable overlaps are rejected.
# [inferred] Faults: ADD extend shift=5; SBFM sf/N mismatch; STP pre-index base overlaps Rt.
raw_rejects = [0, 0xffffffff, 0x0b028020, 0x8b22b420, 0x12401c20,
               0x93001c20, 0xf8408400, 0xa9400000, 0xa9bf0400]
# [inferred] Close the assembled list before raw cases so comma placement is unambiguous.
out += [']', '', 'def reservedCases : List (BitVec 32) := [',
        '  ' + ', '.join(f'0x{word:08x}' for word in raw_rejects),
        ']', '', 'end Validator.Arm64.Tests', '']
content = '\n'.join(out)
target = ROOT/'Cases.lean'
if '--check' in sys.argv:
    if target.read_text() != content:
        raise RuntimeError('assembler fixtures changed')
else:
    target.write_text(content)
print(f'{len(cases)} positive and {len(rejects)} negative assembler-derived decode cases ' + ('verified' if '--check' in sys.argv else 'written'))
