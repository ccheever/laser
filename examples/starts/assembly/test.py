#!/usr/bin/env python3
import os
import pathlib
import subprocess
import tempfile
import time
from build import build
from compiler import compile_text, Error
from check import check, Mach
ROOT=pathlib.Path(__file__).resolve().parent

def run(args):
    p=subprocess.run(args,capture_output=True,text=True)
    if p.returncode: raise RuntimeError(' '.join(map(str,args))+'\n'+p.stdout+p.stderr)
    return p.stdout

def refusal(src):
    try: compile_text(src)
    except Error: return
    raise AssertionError('accepted invalid program: '+src)

def main():
    with tempfile.TemporaryDirectory(prefix='loom-test-',dir='/private/tmp') as td:
        d=pathlib.Path(td); objects=[]; start=time.perf_counter()
        for src in ('public.src','examples/reuse.src','examples/control.src'):
            out=d/(pathlib.Path(src).stem+'.o');build(ROOT/src,out);objects.append(str(out))
        print(f'compile three modules: {(time.perf_counter()-start)*1000:.1f} ms; object bytes: '+str(sum(pathlib.Path(x).stat().st_size for x in objects)))
        exe=d/'tests';run(['clang','-O3',str(ROOT/'tests.c'),*objects,'-o',str(exe)])
        start=time.perf_counter();check(ROOT/'public.src',exe)
        check(ROOT/'examples/reuse.src',exe);check(ROOT/'examples/control.src',exe)
        print(f'check three modules: {(time.perf_counter()-start)*1000:.1f} ms')
        # Check first, then execute exactly the unmodified executable.
        print(run([str(exe)]),end='')
        refusal((ROOT/'bad.src').read_text())
        for src in (
            'fn f(a: read64) { a[0] = 1; return 1; }',
            'fn f() { return missing(1); }',
            'fn f() { return absent; }',
            'fn f() { pin a @ x8 = 0; return a; }',
            'fn f() { nop 0xd65f03c0; return 1; }',
            'fn f() { return f(); }',
            'fn f() { let a = 1; }',
            'fn f(a: read32) { return a; }',
            'fn f() { return 18446744073709551616; }',
            'fn f() { break; return 1; }',
            'fn f() { return 1 / 0; }',
            'fn f() { flags a = 1, 2; return a + 1; }',
            'fn f() { let a = 1; return cc_eq(a); }',
            'fn f(a: edit64) { or4(a,0,a,0,a,0); return 1; }',
            'fn cc_eq() { return 1; }',
            'fn g(a: edit64,b: edit64) { return 1; } fn f(x: edit64) { view a = x[0:3]; view b = x[1:3]; return g(a,b); }',
        ): refusal(src)
        badout=d/'bad.o'
        p=subprocess.run(['python3','-B',str(ROOT/'build.py'),str(ROOT/'bad.src'),str(badout)],capture_output=True,text=True)
        assert p.returncode and not badout.exists() and 'conflicting loans' in p.stderr
        # Mutations are checked only. They are NEVER executed.
        m=Mach(exe,True);start=m.symbols['_unfold'];offset=m.fo+start-m.addr
        for name,at in [('instruction',offset),('destination',m.fo+m.symbols['_compose']-m.addr+0)]:
            data=bytearray(exe.read_bytes())
            if name=='destination':
                cs=m.symbols['_compose'];ce=m.symbols['_loom_end_compose']
                for j in range(cs,ce,4):
                    fo=m.fo+j-m.addr
                    if int.from_bytes(data[fo:fo+4],'little')&0xfc000000==0x94000000:
                        at=fo;break
                else: raise AssertionError('no actual composed call')
            data[at]^=4; altered=d/name;altered.write_bytes(data)
            try: check(ROOT/'public.src',altered)
            except Error: pass
            else: raise AssertionError('checker accepted mutation')
        stale=d/'stale.src';stale.write_text((ROOT/'public.src').read_text().replace('word ^ previous','word | previous'))
        try:check(stale,exe)
        except Error:pass
        else:raise AssertionError('checker accepted stale source')
        try:check(ROOT/'public.src',objects[0])
        except Error:pass
        else:raise AssertionError('checker accepted wrong file type')
        dis=run(['otool','-tv',str(exe)])
        # Save a compact human-readable instruction sample as console output.
        print('linked unfold x9 instructions:')
        for line in dis.splitlines():
            fields=line.split()
            if fields and len(fields[0])==16:
                try: address=int(fields[0],16)
                except ValueError: continue
                if m.symbols['_unfold']<=address<m.symbols['_loom_end_unfold'] and 'x9' in line:
                    print('  '+line.strip())
        print('negative: 17 language refusals, fresh invalid build, instruction/call/source/file-type corruption refusals passed')
if __name__=='__main__':main()
