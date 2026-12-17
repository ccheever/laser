#!/usr/bin/env python3
"""Optional local paired benchmarks; all build products live in a temporary dir."""
import os,tempfile,subprocess,time
from lang import compile_object
from evidence import verify
ROOT=os.path.dirname(os.path.abspath(__file__))
def run(args): subprocess.run(args,check=True)
if __name__=='__main__':
    with tempfile.TemporaryDirectory(prefix='rill-bench-') as d:
        s=open(os.path.join(ROOT,'public.src')).read(); o=d+'/p.o'; compile_object(s,o)
        print('C -O3 comparison',flush=True)
        x=d+'/bc'; run(['clang','-O3',os.path.join(ROOT,'bench.c'),o,'-o',x]);verify(s,x);run([x])
        print('Rust -O, target-cpu=native comparison',flush=True)
        r=d+'/rust.a'; run(['rustc','--edition=2021','--crate-type=staticlib','-O','-C','target-cpu=native','-C','panic=abort',os.path.join(ROOT,'bench.rs'),'-o',r])
        x=d+'/br';run(['clang','-O3','-DRUST_REFERENCE',os.path.join(ROOT,'bench.c'),o,r,'-o',x]);verify(s,x);run([x])
        stack=s.replace('refine unfold using register { pin prev = x9; encode xor = 0xca0b014a; }','refine unfold using stack { }')
        print('Stack replacement versus Rust',flush=True)
        o=d+'/stack.o';compile_object(stack,o);x=d+'/bs';run(['clang','-O3','-DRUST_REFERENCE',os.path.join(ROOT,'bench.c'),o,r,'-o',x]);verify(stack,x);run([x])
