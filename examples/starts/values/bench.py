#!/usr/bin/env python3
import pathlib, tempfile, subprocess, sys, time
ROOT=pathlib.Path(__file__).resolve().parent
with tempfile.TemporaryDirectory(prefix='relation-bench-') as tmp:
    t=pathlib.Path(tmp)
    def run(args): subprocess.run([str(x) for x in args],check=True)
    run([sys.executable,'-B',ROOT/'build.py',ROOT/'public.src',t/'program.o'])
    start=time.perf_counter()
    run(['rustc','--edition=2021','--crate-type=lib','--emit=obj','-C','opt-level=3','-C','panic=abort','-C','target-cpu=native',ROOT/'baseline.rs','-o',t/'rust.o'])
    print('Rust build seconds',round(time.perf_counter()-start,4),'object bytes',(t/'rust.o').stat().st_size,flush=True)
    run(['clang','-O3',ROOT/'bench.c',t/'program.o',t/'rust.o','-o',t/'bench'])
    run([sys.executable,'-B',ROOT/'check.py',ROOT/'public.src',t/'bench'])
    run([t/'bench'])
