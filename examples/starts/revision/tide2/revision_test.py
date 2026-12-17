"""Revision regressions; wrong translations are linked and inspected, never run."""
import pathlib, shutil, struct, sys, tempfile
from test import ROOT, run
from build import Error, compile_source
from meaning import logical, TRUTH
from check import verify


def main():
    # Every accepted scalar logical operation is tested against every other one.
    for op in TRUTH:
        for opc in range(4):
            for invert in range(2):
                word=(1<<31)|(opc<<29)|(10<<24)|(invert<<21)|(10<<16)|((31 if op=='not' else 11)<<5)|10
                truth=[]
                for a,b in ((0,0),(0,1),(1,0),(1,1)):
                    if op=='not': a=0
                    b^=invert
                    truth.append((a&b,a|b,a^b,a&b)[opc])
                try: logical(word,op)
                except Error: assert opc==3 or tuple(truth)!=TRUTH[op]
                else: assert opc!=3 and tuple(truth)==TRUTH[op]
    with tempfile.TemporaryDirectory(prefix='tide-revision-') as name:
        tmp=pathlib.Path(name)
        src=tmp/'logical.src'
        src.write_text('\n'.join('(fn logic_%s ((a u64) (b u64)) (return (%s)))' %
                                 (op, 'not (xor a b)' if op=='not' else op+' (not a) (xor a b)') for op in TRUTH))
        driver=tmp/'driver.c'; driver.write_text('int main(void){return 0;}\n')
        for file in ('build.py','check.py','meaning.py'): shutil.copyfile(ROOT/file,tmp/file)
        original=(tmp/'build.py').read_text()
        mutations=[("'and':0x8a000000", "'and':0xaa000000"),
                   ("'or':0xaa000000", "'or':0xca000000"),
                   ("'xor':0xca000000", "'xor':0xaa000000"),
                   ('0xaa2003ea', '0xaa0003ea')]
        bytecheck="""import pathlib,sys
from build import compile_source
from check import inspect
code,meta=compile_source(sys.argv[1],sys.argv[3]); data=pathlib.Path(sys.argv[2]).read_bytes()
syms,_=inspect(data)
for f in meta:
    address,s=syms['_'+f['name']]; off=s[4]+address-s[2]
    assert data[off:off+f['size']]==code[f['offset']:f['offset']+f['size']]
print('fresh bytes match')
"""
        # Run from a temporary script so imports use only the injected copy.
        (tmp/'bytes.py').write_text(bytecheck)
        for schedule in ('left','right'):
            for old,new in mutations:
                assert old in original
                (tmp/'build.py').write_text(original.replace(old,new))
                run([sys.executable,'-B',tmp/'build.py',src,tmp/'wrong.o','--schedule',schedule])
                run(['clang',driver,tmp/'wrong.o','-o',tmp/'wrong'])
                assert 'fresh bytes match' in run([sys.executable,'-B',tmp/'bytes.py',src,tmp/'wrong',schedule])
                diagnostic=run([sys.executable,'-B',tmp/'check.py',src,tmp/'wrong','--schedule',schedule],False)
                assert 'bitwise meaning:' in diagnostic, diagnostic
        print('PASS: eight consistent translator mistakes match fresh bytes but fail meaning checks; never executed')
        # Runtime-sized, nonadjacent views, read/edit conflicts, and bounds.
        src.write_text('''
(fn paint ((a edit64) (b edit64))
 (if (ne (len a) 0) (do (store a 0 11)))
 (if (ne (len b) 0) (do (store b 0 22))) (return 7))
(fn inspect_read ((a read64) (b edit64))
 (if (ne (len b) 0) (do (store b 0 33))) (return (len a)))
(fn lend ((d edit64) (s u64) (n u64) (t u64) (m u64))
 (return (call paint (view d s n) (view d t m))))
(fn lend_read ((d edit64) (s u64) (n u64) (t u64) (m u64))
 (return (call inspect_read (view d s n) (view d t m))))
''')
        driver.write_text('''#include <stdint.h>
#include <assert.h>
#include <string.h>
extern uint64_t lend(uint64_t*,uint32_t,uint64_t,uint64_t,uint64_t,uint64_t);
extern uint64_t lend_read(uint64_t*,uint32_t,uint64_t,uint64_t,uint64_t,uint64_t);
int main(void){
 for(unsigned s=0;s<=8;s++)for(unsigned n=0;n<=8-s;n++)
 for(unsigned t=0;t<=8;t++)for(unsigned m=0;m<=8-t;m++){
 uint64_t d[8]={0}, want[8]={0}; int overlap=n&&m&&s<t+m&&t<s+n;
 uint64_t r=lend(d,8,s,n,t,m);
 assert(r==(overlap?UINT64_MAX:7));
 if(!overlap){if(n)want[s]=11;if(m)want[t]=22;}
 assert(!memcmp(d,want,sizeof d));
 memset(d,0,sizeof d);memset(want,0,sizeof want);
 r=lend_read(d,8,s,n,t,m);assert(r==(overlap?UINT64_MAX:n));
 if(!overlap&&m)want[t]=33;assert(!memcmp(d,want,sizeof d));
 }
 uint64_t d[8]={0}; assert(lend(d,8,9,0,0,0)==UINT64_MAX);
 assert(lend(d,8,0,9,0,0)==UINT64_MAX);for(int i=0;i<8;i++)assert(d[i]==0);
}
''')
        for schedule in ('left','right'):
            run([sys.executable,'-B',ROOT/'build.py',src,tmp/'views.o','--schedule',schedule])
            run(['clang','-O2',driver,tmp/'views.o','-o',tmp/'views'])
            verify(src,tmp/'views',schedule); run([tmp/'views'])
        for actuals in ('d d','(view d 0 3) (view d 2 2)'):
            src.write_text('(fn p ((a edit64) (b edit64)) (return 1)) (fn q ((d edit64)) (return (call p '+actuals+')))')
            try: compile_source(src)
            except Error as e: assert 'conflicting loans' in str(e)
            else: raise AssertionError('definite overlap accepted')
        print('PASS: 8100 edit/edit and read/edit view cases across both schedules, bounds and static overlap rejection')

if __name__=='__main__': main()
