#!/usr/bin/env python3
import pathlib
import tempfile
import subprocess
import time
from build import build
from check import check
ROOT=pathlib.Path(__file__).resolve().parent

def run(args):
    p=subprocess.run(args,capture_output=True,text=True)
    if p.returncode:raise RuntimeError(p.stderr)
    return p.stdout
with tempfile.TemporaryDirectory(prefix='loom-bench-',dir='/private/tmp') as td:
    d=pathlib.Path(td);obj=d/'loom.o';asm=d/'loom.s'
    start=time.perf_counter();p=build(ROOT/'public.src',obj,asm)
    print(f'public compile {(time.perf_counter()-start)*1000:.1f} ms, object {obj.stat().st_size} B, assembly {asm.stat().st_size} B')
    r=d/'rust.o';start=time.perf_counter()
    run(['rustc','--edition=2021','--crate-type=lib','--emit=obj','-C','opt-level=3','-C','panic=abort',str(ROOT/'baseline.rs'),'-o',str(r)])
    print(f'Rust compile {(time.perf_counter()-start)*1000:.1f} ms, object {r.stat().st_size} B')
    exe=d/'bench';run(['clang','-O3',str(ROOT/'bench.c'),str(obj),str(r),'-o',str(exe)])
    check(ROOT/'public.src',exe)
    print(run([str(exe)]),end='')
    # Print a bounded range from actual linked code, using symbol addresses rather than alias labels.
    from check import Mach
    m=Mach(exe,True); dis=run(['otool','-tv',str(exe)])
    print('linked unfold hot-path instructions (excerpt):')
    lines=[]
    for line in dis.splitlines():
        fields=line.split()
        if fields and len(fields[0])==16:
            try:a=int(fields[0],16)
            except ValueError:continue
            if m.symbols['_unfold']<=a<m.symbols['_loom_end_unfold']:lines.append(line)
    for i,line in enumerate(lines):
        if '\teor\t' in line:
            print('\n'.join(lines[max(0,i-5):i+12]));break
