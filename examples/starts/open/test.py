#!/usr/bin/env python3
"""All artifacts live in a disposable temporary directory. No dependencies."""
import os, subprocess, sys, tempfile, struct, time
from pathlib import Path
from native import Mach, run
ROOT=Path(__file__).resolve().parent

def cmd(xs,ok=True):
    p=subprocess.run([str(x) for x in xs],cwd=ROOT,text=True,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
    if (p.returncode==0)!=ok: raise RuntimeError('unexpected result: '+str(xs)+'\n'+p.stdout+p.stderr)
    print((p.stdout+p.stderr).strip()); return p

def main():
    with tempfile.TemporaryDirectory(prefix='.sprig-test-',dir=ROOT) as t:
        d=Path(t); begin=time.monotonic()
        for src,name in [('public.src','public'),('examples/general.src','general'),('examples/unfold_plain.src','plain')]:
            cmd([sys.executable,'-B','build.py',src,d/(name+'.o')])
        spaced=d/'source with spaces.src';spaced.write_text('fn identity(value: u64) -> u64 { return value; }')
        cmd([sys.executable,'-B','build.py',spaced,d/'object with spaces.o'])
        elapsed=time.monotonic()-begin
        cmd(['rustc','--crate-type','lib','--emit','obj','-C','opt-level=3','-C','panic=abort','baseline.rs','-o',d/'rust.o'])
        cmd(['clang','-O3','-arch','arm64','test.c',d/'public.o',d/'general.o',d/'plain.o',d/'rust.o','-o',d/'tests'])
        cmd([sys.executable,'-B','check.py','public.src',d/'tests'])
        cmd([sys.executable,'-B','check.py','examples/general.src',d/'tests'])
        cmd([sys.executable,'-B','check.py','examples/unfold_plain.src',d/'tests'])
        # The section contains independent certificates when linking several source units:
        # verify a separate executable containing only the public unit.
        (d/'driver.c').write_text('int main(void){return 0;}\n')
        cmd(['clang','-arch','arm64',d/'driver.c',d/'public.o','-o',d/'checked'])
        cmd([sys.executable,'-B','check.py','public.src',d/'checked'])
        # Execute only code that was compiled here without subsequent mutation.
        cmd([d/'tests',*(['bench'] if '--bench' in sys.argv else [])])
        invalid={
            'unknown':'fn q(a: u64) -> u64 { return mystery(a); }',
            'recursion':'fn q(a: u64) -> u64 { return q(a); }',
            'readwrite':'fn q(a: read64) -> u64 { a[0] = 1; return 0; }',
            'pin':'fn q(a: u64) -> u64 { var x @x30 = a; return x; }',
            'instruction':'fn q() -> u64 { insn bogus; return 0; }',
            'type':'fn q(a: read64) -> u64 { return a + 1; }',
            'syntax':'fn q(',
            'editread':'fn use(a: edit64,b: read64) -> u64 { return 0; } fn q(a: edit64) -> u64 { return use(a,a); }',
            'overlap':'fn use(a: edit64,b: edit64) -> u64 { return 0; } fn q(a: edit64) -> u64 { return use(a[0:3],a[2:4]); }',
        }
        cmd([sys.executable,'-B','build.py','bad.src',d/'bad.o'],False);assert not (d/'bad.o').exists()
        for name,src in invalid.items():
            f=d/(name+'.src');f.write_text(src)
            cmd([sys.executable,'-B','build.py',f,d/(name+'.o')],False); assert not (d/(name+'.o')).exists()
        stale=d/'stale.src';stale.write_text((ROOT/'public.src').read_text()+'\n// changed identity\n')
        cmd([sys.executable,'-B','check.py',stale,d/'checked'],False)
        cmd([sys.executable,'-B','check.py','public.src',d/'public.o'],False)
        (d/'truncated').write_bytes(b'bad')
        cmd([sys.executable,'-B','check.py','public.src',d/'truncated'],False)
        # Mutated artifacts are inspected only, NEVER executed.
        data=bytearray((d/'checked').read_bytes());m=Mach(data);sec=m.section('__text')
        off=sec['off']+m.syms['_unfold']['value']-sec['addr']; data[off]^=1
        (d/'corrupt').write_bytes(data);cmd([sys.executable,'-B','check.py','public.src',d/'corrupt'],False)
        data=bytearray((d/'checked').read_bytes());start=m.syms['_compose']['value'];end=m.syms['__sprig_end_compose']['value']
        found=False
        for a in range(start,end,4):
            off=sec['off']+a-sec['addr']; word=struct.unpack_from('<I',data,off)[0]
            if word>>26==0x25:
                delta=m.syms['_unfold']['value']-a;struct.pack_into('<I',data,off,0x94000000|((delta//4)&0x3ffffff));found=True;break
        assert found
        (d/'wrong-call').write_bytes(data);cmd([sys.executable,'-B','check.py','public.src',d/'wrong-call'],False)
        print('four source builds (including spaced paths): %.3fs; public object: %d bytes; linked public executable: %d bytes'%(elapsed,(d/'public.o').stat().st_size,(d/'checked').stat().st_size))
        if '--disassemble' in sys.argv:
            print(run(['llvm-objdump','--disassemble',str(d/'checked')]))
        print('PASS: compiler refusals, stale source, changed instruction, changed call destination; corrupted files never executed')
if __name__=='__main__':main()
