#!/usr/bin/env python3
"""Revision regressions; faulty linked images are read only, never executed."""
import pathlib
import shutil
import subprocess
import tempfile
import time
from build import build
from check import check, Mach
from compiler import compile_text, Error
from meaning import check_meaning

ROOT = pathlib.Path(__file__).resolve().parent
SOURCE = '''
fn mix(a: u64, b: u64) { return (a ^ b) | (a & ~b); }
fn paint(a: edit64, b: edit64) {
    if a.len > 0 { a[0] = 11; }
    if b.len > 0 { b[0] = 22; }
    return 1;
}
fn partition(x: edit64, n: u64, next: u64) {
    let start = 0;
    view a = x[start:n];
    start = next;
    view b = x[start:n];
    return paint(a, b);
}
fn nested(x: edit64, n: u64, next: u64) {
    view parent = x[0:x.len];
    let start = 0;
    view a = parent[start:n];
    start = next;
    view b = parent[start:n];
    return paint(a, b);
}
'''
DRIVER = '''
#include <stdint.h>
#include <assert.h>
uint64_t mix(uint64_t, uint64_t);
uint64_t partition(uint64_t*, uint32_t, uint64_t, uint64_t);
uint64_t nested(uint64_t*, uint32_t, uint64_t, uint64_t);
int main(void) {
    assert(mix(10, 12) == ((10 ^ 12) | (10 & ~12ULL)));
    for (int variant = 0; variant < 2; ++variant) {
        uint64_t (*f)(uint64_t*, uint32_t, uint64_t, uint64_t) = variant ? nested : partition;
        for (unsigned n = 0; n <= 8; ++n) {
            uint64_t x[16] = {0};
            assert(f(x, 16, n, n) == 1);
            if (n) { assert(x[0] == 11 && x[n] == 22); }
            for (int i = 0; i < 16; ++i) x[i] = 0;
            if (n > 1) {
                assert(f(x, 16, n, n-1) == UINT64_MAX);
                for (int i = 0; i < 16; ++i) assert(x[i] == 0);
            }
        }
        uint64_t x[16] = {0};
        assert(f(x, 16, 9, 9) == UINT64_MAX);
        for (int i = 0; i < 16; ++i) assert(x[i] == 0);
    }
}
'''


def run(args):
    p = subprocess.run(list(map(str, args)), capture_output=True, text=True)
    assert p.returncode == 0, p.stdout + p.stderr
    return p


def main():
    with tempfile.TemporaryDirectory(prefix='loom-revision-', dir='/private/tmp') as td:
        d = pathlib.Path(td)
        src, obj, exe = d/'ordinary.src', d/'ordinary.o', d/'ordinary'
        src.write_text(SOURCE); driver = d/'driver.c'; driver.write_text(DRIVER)
        build(src, obj)
        run(['clang', '-O2', driver, obj, '-o', exe])
        check(src, exe)
        actual = Mach(exe, True)
        t = time.perf_counter()
        for _ in range(100): check_meaning(SOURCE, actual)
        print(f'independent scan (four small functions): {(time.perf_counter()-t)*10:.3f} ms/scan')
        run([exe])  # Only the checked, correct image is executed.
        for views in ('view a = x[0:3]; view b = x[1:3];', ''):
            bad = 'fn f(x: edit64) { ' + views + ' return paint(' + ('a,b' if views else 'x,x') + '); }'
            try: compile_text(SOURCE + bad)
            except Error: pass
            else: raise AssertionError('accepted definite overlap')
        # A temporary translator and its own rebuilding checker share the same fault.
        mutant = d/'translator'; mutant.mkdir()
        for name in ('compiler.py', 'build.py', 'check.py', 'meaning.py'):
            shutil.copyfile(ROOT/name, mutant/name)
        compiler = mutant/'compiler.py'; original = compiler.read_text()
        for old, new in (("'^':'eor'", "'^':'orr'"), ("'&':'and'", "'&':'eor'"),
                         ("'|':'orr'", "'|':'and'"), ('mvn x10, x10', 'neg x10, x10')):
            assert old in original
            compiler.write_text(original.replace(old, new))
            faulty_obj, faulty_exe = d/'fault.o', d/'fault'
            run(['python3', '-B', mutant/'build.py', src, faulty_obj])
            run(['clang', '-O2', driver, faulty_obj, '-o', faulty_exe])
            p = subprocess.run(['python3', '-B', str(mutant/'check.py'), str(src), str(faulty_exe)],
                               capture_output=True, text=True)
            # This diagnostic occurs only AFTER every rebuild byte/call comparison passed.
            assert p.returncode and 'semantic bitwise mismatch' in p.stderr, p.stdout + p.stderr
            print('refused consistent translator fault after byte identity:', old, '->', new)
        print('revision: runtime disjoint/empty/nested loans, guarded overlaps, static refusals passed')

if __name__ == '__main__': main()
