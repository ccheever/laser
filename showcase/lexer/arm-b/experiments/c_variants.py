#!/usr/bin/env python3
"""[inferred] Patch only raw copies of emitted C; no arm-c source edits."""
import sys
sys.dont_write_bytecode = True
import json
import os
from pathlib import Path
import shutil
import subprocess
from attribution import HERE, B, ROOT, RAW, FLAGS, sha

def substitute_function(source, signature, body):
    start = source.index(signature + ' {')
    opening = start + len(signature) + 1
    depth = 1
    i = opening + 1
    while depth:
        depth += (source[i] == '{') - (source[i] == '}')
        i += 1
    return source[:opening] + '{\n' + body + '\n}' + source[i:]

def main():
    candidates = list((RAW / 'c-target/release/build').glob('*/out/main.c'))
    assert len(candidates) == 1, 'expected one pinned emitted C source'
    emitted = candidates[0].parent
    original = (emitted / 'main.c').read_text()
    common = next((RAW / 'c-target/release/deps').glob('liblexer_common-*.rlib'))
    receipts = {}
    for name, scans, scalar in [('c-direct-scalar', 'ilq', True), ('c-vector', 'ilq', False),
                                 ('c-vector-ident', 'i', False), ('c-vector-line', 'l', False),
                                 ('c-vector-quote', 'q', False)]:
        dest = RAW / name
        dest.mkdir(exist_ok=True)
        source = '#include "direct_scan.h"\n' + original
        if 'i' in scans:
            source = substitute_function(source,
                'static uint64_t f_ident_end(t4 l0_b, uint64_t l1_start, uint64_t l2_limit)',
                'return attr_ident(l0_b.ptr, l1_start, l2_limit);')
        if 'l' in scans:
            begin = source.index('for (;;) {', source.index('uint64_t l11_physical_end = v22;'))
            end = source.index('brk23: ;', begin) + len('brk23: ;')
            source = source[:begin] + 'l11_physical_end = attr_newline(l0_b.ptr, l11_physical_end, l1_n);\n' + source[end:]
        if 'q' in scans:
            begin = source.index('bool v190 = false;')
            end = source.index(' l13_kind = ((uint32_t)3LL);', begin)
            source = source[:begin] + '''
uint32_t attr_bad = attr_quoted(l0_b.ptr, &l6_i, l1_end);
if (attr_bad) return attr_bad;
''' + source[end:]
        (dest / 'main.c').write_text(source)
        shutil.copy2(HERE / 'direct_scan.h', dest / 'direct_scan.h')
        bridge = (emitted / 'bridge-O3.c').read_text()
        (dest / 'bridge.c').write_text(bridge)
        subprocess.run(['clang', '-std=c11', '-O3', '-ffp-contract=off', '-mcpu=native', '-g', '-w',
                        '-fno-strict-aliasing', '-DLSR_COUNT_ALLOC', f'-DATTR_SCALAR={int(scalar)}',
                        '-c', str(dest / 'bridge.c'), '-o', str(dest / 'scan.o')], check=True)
        subprocess.run(['ar', 'crs', str(dest / 'libscan.a'), str(dest / 'scan.o')], check=True)
        wrapper = '''
extern crate lexer_common;
use lexer_common::{LexOut, Token, Refusal};
extern "C" { fn arm_c_O3(src: *const u8, n: usize, toks: *mut Token, cap: usize, refs: *mut Refusal) -> LexOut; }
unsafe fn lex(src: *const u8, n: usize, toks: *mut Token, cap: usize, refs: *mut Refusal) -> LexOut {
    arm_c_O3(src, n, toks, cap, refs)
}
fn main() { lexer_common::harness_main("NAME", lex) }
'''.replace('NAME', name)
        (dest / 'main.rs').write_text(wrapper)
        command = ['rustc', '--edition=2021', '-C', 'opt-level=3', '-C', 'debuginfo=1', '-C', 'target-cpu=native',
                   str(dest / 'main.rs'), '--extern', f'lexer_common={common}', '-L', f'native={dest}',
                   '-l', 'static=scan', '-l', 'm', '-o', str(RAW / 'bin' / name)]
        subprocess.run(command, check=True)
        receipts[name] = dict(scans=scans, scalar=scalar, input_c_sha256=sha(emitted / 'main.c'),
                              output_c_sha256=sha(dest / 'main.c'), binary_sha256=sha(RAW / 'bin' / name), command=command)
        print(f'built {name}', flush=True)
    (RAW / 'c-builds.json').write_text(json.dumps(receipts, indent=2) + '\n')

if __name__ == '__main__': main()
