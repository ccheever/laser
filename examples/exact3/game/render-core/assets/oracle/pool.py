"""Time the same public method calls, or require a successful ABI trace."""
import json
import os
from pathlib import Path
import random
import statistics
import subprocess


def compile_pool(run,work,tree,env,label):
    game = tree/'game'
    fixture = (game/'render-core/tests/mips.rs').read_text().split('#[test]')[0]
    src = work/'pool.rs'
    src.write_text(fixture+Path(__file__).with_suffix('.rs').read_text())
    out = run('cargo','build','--offline','--locked','--message-format=json','--release',
              '-p','exact-game-render-core',cwd=game,env=env)
    libs={obj['target']['name']:p for line in out.splitlines() if line.startswith('{')
          for obj in [json.loads(line)] for p in obj.get('filenames',[]) if p.endswith(('.rlib','.dylib','.so'))}
    flags=['-Ldependency='+str(folder) for folder in sorted({Path(path).parent for path in libs.values()})]
    for lib in ('exact_game_render_core','exact_gpu_device'):
        flags+=['--extern',lib+'='+libs[lib]]
    if label=='joined':
        flags+=['-L'+str(Path(env['CARGO_TARGET_DIR']).parent/'rc-ffi')]
    exe=work/('pool-'+label)
    run('rustc','--edition=2021','-O','-C','overflow-checks=yes',src,*flags,'-o',exe,cwd=game,env=env)
    return exe


def bench(work,stock,joined):
    samples = []
    print('sample,first,rust_ns,k_ns,control_ns,digest,bound,rust_capacity,k_capacity')
    for i in range(24):
        arms=[stock,joined,stock]
        results=[None]*3
        for j in range(3):
            slot=(i+j)%3
            results[slot]=list(map(int,subprocess.check_output([arms[slot]],text=True,cwd=work).split(',')))
        a,b,c=results
        assert a[1:3]==b[1:3]==c[1:3] and a[2]==16
        if i>=3:
            sample=[a[0],b[0],c[0]]
            samples.append(sample)
            print(i-3,i%3,*sample,a[1],a[2],a[3],b[3],sep=',')
    for arm in [1,2]:
        rng=random.Random(134)
        ratios=[100*(row[arm]/row[0]-1) for row in samples]
        median=statistics.median
        boot=sorted(median(rng.choices(ratios,k=len(samples))) for _ in range(10000))
        print(arm,'paired median percent and bootstrap 95% interval',median(ratios),boot[250],boot[9750])


def check(work,stock,joined):
    expected = subprocess.check_output([stock],cwd=work,text=True).strip().split(',')
    actual = subprocess.check_output([joined],cwd=work,text=True).strip().split(',')
    assert expected[1:]==actual[1:]
    witnesses={}
    for entry in ['rc_layer_bound','rc_assets_minimum']:
        p=subprocess.run([joined],cwd=work,env=dict(os.environ,RC_CHECK_CALL=entry),
                         text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        assert p.returncode and 'BYPASSED '+entry in p.stdout,entry
        witnesses[entry]='pool.rs'
    return witnesses
