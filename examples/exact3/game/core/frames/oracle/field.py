"""Run Field at the stock sizes and compare the predicates the tests assert."""
from pathlib import Path
import os
import re

here=Path(__file__).resolve().parent


def harvest(log):
    costs=re.findall(r'N=(\d+) changed=(\d+) allocations=(\d+) lookups=(\d+)',log)
    steps=re.findall(r'lookup work N=(\d+) steps=(\d+) bound=(\d+) seed=(true|false)',log)
    lines=[]
    for n in (1000,64000):
        # The single-threaded debug binary runs unseeded first, then
        # SecondLookup and FreshRun in source order.
        ordinary,second,fresh=[list(map(int,r[1:])) for r in costs if int(r[0])==n]
        assert ordinary==[n,0,n] and second[2]>n and fresh[1]>0
        counts={seed:int(count) for size,count,bound,seed in steps if int(size)==n==int(bound)}
        assert counts['false']==n and counts['true']>n
        for seed,(changed,allocations,reads) in enumerate([ordinary,second,fresh]):
            assert changed==n
            refused=int(changed!=n or allocations!=0 or reads!=n)
            lines.append(f'{n} {seed} {changed} {refused}')
        lines.append(f'{n} 3 {n} {int(counts["true"]>n)}')
    return '\n'.join(lines)+'\n'


def controls(run):
    # Compile each injected callback independently. Each entry supplies
    # a constant fault to the same nine-presentation game.
    for seed in (1,2,3):
        path=Path(f'control{seed}.lsrk')
        path.write_text(f'''from "field_game.lsrk" import gc_frames_field

@export_abi
pub fn gc_frames_control(n: u32) -> u64:
	return gc_frames_field(n:, frames: 9, seed: {seed})
''')
        run(2,os.environ['LASER'],'build',path,'--release','--lean','--target=wasm32',
            '-o',f'control{seed}.wasm')


def measure(run):
    cc=['cc','-O3','-std=gnu11','-Ifield_abi']
    run(2,*cc,here/'field.c','libfield.a','-lm','-o','plain')
    native=run(2,'./plain')
    controls(run)
    wasm=run(2,'node',here/'field.mjs')
    assert native==wasm,(native,wasm)
    run(2,os.environ['LASER'],'build','field_game.lsrk','--release','--lean',
        '--force-all-checks','--target=native64','--emit-abi','forced')
    run(2,'clang','-std=gnu11','-O1','-fsanitize=address,undefined','-fno-sanitize-recover=all',
        '-Iforced',here/'field.c',*sorted(Path('forced').glob('*.c')),'-lm','-o','sanitized')
    assert run(2,'./sanitized')==native
    objects=[]
    for src in sorted(Path('field_abi').glob('*.c')):
        args=['-Dlaser_gc_frames_cost_turn=measured'] if src.stem=='field' else []
        if src.stem=='presentation': args=['-Dlaser_gc_calls_present=fixed_call']
        obj=src.stem+'.o'
        run(2,*cc,'-include',here/'watch.h',*args,'-c',src,'-o',obj)
        objects.append(obj)
    run(2,*cc,'-DOBSERVE',here/'field.c',*objects,'-lm','-o','observe')
    observed=run(2,'./observe')
    Path('field.log').write_text(observed)
    lines=[]
    runs=[]
    for line,measurement in zip(native.splitlines(),observed.splitlines(),strict=True):
        n,seed,result,allocated,*times=map(int,measurement.split())
        assert line==f'{n} {seed} {result}'
        changed=(result>>32)&0x7fffffff
        reads=result&0xffffffff
        assert changed==n and (result>>63)==int(seed==2)
        runs.append(dict(n=n,seed=seed,report=changed,lookups=reads,allocations=allocated))
        if seed in (0,4):
            cut=100 if seed==4 else 0
            fixed_alloc,*fixed_ns=times[cut:]
            times=times[:cut]
            assert reads==n and allocated==fixed_alloc==0
            assert len(fixed_ns)==cut
            runs[-1]['fixed_allocations']=fixed_alloc
        if seed in (1,3): assert reads>n
        if seed==2: assert allocated>0
        if seed==4:
            assert n==64000 and len(times)==100
            runs[-1].update(samples_ns=times.copy(),fixed_samples_ns=fixed_ns,
                            fixed_median_ns=sorted(fixed_ns)[50])
            times.sort()
            runs[-1].update(min_ns=times[0],median_ns=times[50],max_ns=times[99])
        else:
            refused=int(reads>n) if seed==3 else int(changed!=n or allocated!=0 or reads!=n)
            lines.append(f'{n} {seed} {changed} {refused}')
    assert len(runs)==9 and runs[-1]['seed']==4
    assert '\n'.join(lines)+'\n'==(here/'field.txt').read_text()
    print('Field native64 and wasm32',[{k:v for k,v in run.items() if not isinstance(v,list)} for run in runs],flush=True)
    return runs
