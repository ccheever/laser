#!/usr/bin/env python3
"""Focused placement tests; linked code is checked before execution."""
import re, sys, tempfile
from pathlib import Path
from lang import Compiler, Error
from native import build, run, ROOT
from check import check

DRIVER = r'''
#include <stdint.h>
#include <stdio.h>
extern uint64_t fold_words(uint64_t *, uint32_t, uint64_t);
static uint64_t rng = 123;
static uint64_t next(void) {
    rng ^= rng << 13; rng ^= rng >> 7; rng ^= rng << 17; return rng;
}
int main(void) {
    uint64_t a[64], b[64];
    for (unsigned t = 0; t < 2000; ++t) {
        unsigned n = t % 65;
        uint64_t seed = t == 0 ? UINT64_MAX : next();
        uint64_t left = seed, right = seed ^ 0x9e37;
        for (unsigned i = 0; i < n; ++i) a[i] = b[i] = next();
        for (unsigned i = 0; i < n; ++i) {
            uint64_t mixed = b[i] ^ i;
            uint64_t word = mixed ^ (((uint64_t)i + mixed) << 1);
            left ^= word; right += left; b[i] = right;
        }
        if (fold_words(a, n, seed) != (left ^ right)) return 1;
        for (unsigned i = 0; i < n; ++i) if (a[i] != b[i]) return 2;
    }
    puts("PASS: 2,000 placement cases, empty through 64-word loops");
    return 0;
}
'''

def function(dis, name):
    return dis.split('<_'+name+'>:\n',1)[1].split('\n\n',1)[0]

def inspect(dis, regs):
    caller=function(dis,'fold_words'); helper=function(dis,'fold_step')
    a,b=regs
    for body in (caller,helper):
        # Both functions modify these callee-saved registers and must preserve
        # their incoming values. Inspect actual linked save/restore operands.
        for op in ('stp','ldp'):
            assert re.search(r'\b'+op+r'\s+'+b+r', '+a+r', \[sp',body), body
    assert re.search(r'\bbl\s+[^\n]*<_fold_step>',caller), caller
    assert re.search(r'\beor\s+'+a+', '+a+r', x0',caller), caller
    assert re.search(r'\badd\s+'+b+', '+b+', '+a,caller), caller
    assert re.search(r'\beor\s+'+a+', '+a+', '+b,helper), helper
    assert re.search(r'\bb.ne\s+',caller), caller
    print('PASS: linked '+a+'/'+b+' updates, real BL, caller/helper saves and restores')

def refusals():
    helper='fn h(v: u64) -> u64 { return v + 1; } '
    bodies=[
        'var a @x9 = v; var b @x19 = v; h(v); return a + b;',
        'h(v); var a @x12 = v; return a;',
        'var a @x19 = v; var b @x19 = v; return a + b;',
        'var a @x23 = v; return a;',
        'var a @x18 = v; return a;',
        'var a @x19 = vec(v,v); return 0;',
        'var a @x9 = v; while v { h(a); break; } return a;',
        'var a @x19 = v; if v { var b @x9 = v; h(a); } return a;',
        'var a @x9 = h(v); return a;',
    ]
    for body in bodies:
        try: Compiler(helper+'fn f(v: u64) -> u64 {'+body+'}').compile()
        except Error: pass
        else: raise AssertionError('accepted impossible pin: '+body)
    # Scope reuse, declaration after calls, nested calls, all four registers.
    safe=helper+'''fn f(v: u64) -> u64 {
        h(v); var a @x21 = v; var b @x22 = h(a);
        if v { var c @x19 = h(h(a)); insn add c, b; }
        var d @x19 = h(b); var e @x20 = d;
        return h(a + b + d + e);
    }'''
    Compiler(safe).compile()
    print('PASS: caller-saved conflicts, duplicate/unsupported/vector pins refused; safe scopes accepted')
    return safe

def main():
    safe=refusals()
    with tempfile.TemporaryDirectory(prefix='.sprig-placement-',dir=ROOT) as t:
        d=Path(t); (d/'driver.c').write_text(DRIVER)
        (d/'scopes.src').write_text(safe); build(d/'scopes.src',d/'scopes.o')
        (d/'scopes.c').write_text('''#include <stdint.h>
extern uint64_t f(uint64_t);
int main(void) {
    for (uint64_t i=0; i<100; ++i) if (f(i) != 4*i+6) return 1;
    return 0;
}
''')
        run(['clang','-O2','-arch','arm64',str(d/'scopes.c'),str(d/'scopes.o'),'-o',str(d/'scopes')])
        check(d/'scopes.src',d/'scopes'); run([str(d/'scopes')])
        source=(ROOT/'examples/call_placed.src').read_text()
        for regs in [('x19','x20'),('x21','x22')]:
            src=d/'call.src'
            src.write_text(source.replace('x19',regs[0]).replace('x20',regs[1]))
            build(src,d/'call.o')
            run(['clang','-O2','-arch','arm64',str(d/'driver.c'),str(d/'call.o'),'-o',str(d/'call')])
            check(src,d/'call')
            dis=run(['llvm-objdump','--disassemble',str(d/'call')])
            inspect(dis,regs)
            if '--disassemble' in sys.argv:
                print(function(dis,'fold_step')); print(function(dis,'fold_words'))
            print(run([str(d/'call')]).strip())
        # Preserve original two-pin leaf programs and their linked evidence.
        (d/'empty.c').write_text('int main(void) { return 0; }\n')
        for name in ('placed','swapped'):
            src=ROOT/(name+'.src'); build(src,d/'leaf.o')
            run(['clang','-arch','arm64',str(d/'empty.c'),str(d/'leaf.o'),'-o',str(d/'leaf')])
            check(src,d/'leaf')
        try: build(ROOT/'conflict.src',d/'conflict.o')
        except Error: pass
        else: raise AssertionError('accepted conflicting original pins')
        assert not (d/'conflict.o').exists()
    print('PASS: placement suite; temporary artifacts removed')

if __name__=='__main__': main()
