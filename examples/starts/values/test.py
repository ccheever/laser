#!/usr/bin/env python3
import pathlib, subprocess, tempfile, sys, time, struct
from build import generate, Error
from check import Mach
ROOT=pathlib.Path(__file__).resolve().parent

def run(args,ok=True):
    p=subprocess.run([str(x) for x in args],text=True,capture_output=True)
    if (p.returncode==0)!=ok: raise RuntimeError('unexpected exit: '+' '.join(map(str,args))+'\n'+p.stdout+p.stderr)
    if p.stdout: print(p.stdout,end='')
    return p

def main():
    with tempfile.TemporaryDirectory(prefix='relation-tests-') as tmp:
        t=pathlib.Path(tmp); start=time.perf_counter()
        run([sys.executable,'-B',ROOT/'build.py',ROOT/'public.src',t/'public.o'])
        print('public build seconds:',round(time.perf_counter()-start,4),'object bytes:',(t/'public.o').stat().st_size)
        run([sys.executable,'-B',ROOT/'build.py',ROOT/'examples.src',t/'examples.o'])
        run(['clang','-O3',ROOT/'test.c',t/'public.o',t/'examples.o','-o',t/'native'])
        start=time.perf_counter();run([sys.executable,'-B',ROOT/'check.py',ROOT/'public.src',t/'native'])
        print('check seconds:',round(time.perf_counter()-start,4),'executable bytes:',(t/'native').stat().st_size)
        run([sys.executable,'-B',ROOT/'check.py',ROOT/'examples.src',t/'native'])
        run([t/'native'])
        bad=run([sys.executable,'-B',ROOT/'build.py',ROOT/'bad.src',t/'bad.o'],False)
        assert 'conflicting loans' in bad.stderr and not (t/'bad.o').exists()
        negative=[
          'def f(a: read64) -> u64:\n    a[0] = 1\n    return 0\n',
          'def f(a: u64) -> u64:\n    return mystery(a)\n',
          'def f(a: u64) -> u64:\n    return f(a)\n',
          'def f(a: u64) -> u64:\n    b = pin("x10", a)\n    return b\n',
          'def f(a: u64) -> u64:\n    if a == 0:\n        return 0\n',
          'def f(a: u64) -> u64:\n    encoding(0)\n    return a\n',
          'def g(a: u64) -> u64:\n    return a\ndef f(a: u64) -> u64:\n    b = pin("x9", a)\n    return g(b)\n',
        ]
        negative.extend([
          'def f(a: u64) -> u64:\n    for i in range(0, a, extra=1):\n        a = i\n    return a\n',
          'def len(a: u64) -> u64:\n    return a\n',
          'def h(a: edit64, b: edit64) -> u64:\n    return 1\ndef f(a: edit64) -> u64:\n    outer = view(a, 2, 2)\n    inner = view(outer, 0, 1)\n    return h(outer, inner)\n',
        ])
        for source in negative:
            try: generate(source)
            except Error: pass
            else: raise RuntimeError('accepted invalid source '+source)
        m=Mach(t/'native'); s=m.symbols['_unfold']; data,sec,delta,off=m.text(s,4)
        corrupted=bytearray(m.data);corrupted[off]^=1;(t/'corrupt').write_bytes(corrupted)
        run([sys.executable,'-B',ROOT/'check.py',ROOT/'public.src',t/'corrupt'],False)
        # Change a linked BL's destination while preserving the instruction opcode.
        s=m.symbols['_compose'];data,_,_,off=m.text(s,100)
        pos=next(i for i in range(0,len(data),4) if struct.unpack_from('<I',data,i)[0]&0xfc000000==0x94000000)
        corrupted=bytearray(m.data);word=struct.unpack_from('<I',corrupted,off+pos)[0];struct.pack_into('<I',corrupted,off+pos,(word&0xfc000000)|((word+1)&0x3ffffff));(t/'wrongcall').write_bytes(corrupted)
        run([sys.executable,'-B',ROOT/'check.py',ROOT/'public.src',t/'wrongcall'],False)
        stale=(ROOT/'public.src').read_text().replace('return 2','return 3');(t/'stale.src').write_text(stale)
        run([sys.executable,'-B',ROOT/'check.py',t/'stale.src',t/'native'],False)
        (t/'garbage').write_text('not an executable')
        run([sys.executable,'-B',ROOT/'check.py',ROOT/'public.src',t/'garbage'],False)
        print('negative: source errors, corruption, wrong call, stale source, unsupported file all refused; corrupted files never executed')
if __name__=='__main__': main()
