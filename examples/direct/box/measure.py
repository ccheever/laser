"""@ref LLP 0048.002#revision-before-timing — run after run.py."""
from pathlib import Path
from itertools import product
import json
import random
import re
import subprocess as sp
import sys

from run import HERE, FLAGS, GROUPS, YUV, archive, run


def link(w, name, order, build, pad):
    d = w/name
    root = d/f'{order}{build}'
    root.mkdir()
    y = w/'libyuv'
    objects = []
    for s in ('scale_neon64','scale_any','scale_common'):
        obj = root/(s+'.o')
        run('clang++','-O3','-mcpu=native','-I',y/'include','-c',y/'source'/(s+'.cc'),'-o',obj)
        objects.append(obj)
    kernel = root/'kernel.o'
    run('clang','-c',d/'body.s','-o',kernel)
    objects.insert(0 if order=='first' else len(objects),kernel)
    # Vary placement without modifying any kernel.
    (root/'gap.s').write_text('.text\n.globl _gap\n.no_dead_strip _gap\n_gap:\n.space %d\n'%pad)
    run('clang','-c',root/'gap.s','-o',root/'gap.o')
    objects.insert(0,root/'gap.o')
    objects.append(w/'abi/libbox.a')
    lib = root/'libcontrols.rlib'
    run('rustc',*FLAGS,'--crate-name','controls','--crate-type=rlib',HERE/'rust.rs','-o',lib)
    binary = root/'bench'
    names=['_laser_trial','_ScaleRowDown2Box_NEON']
    if order=='last':
        names.reverse()
    (root/'layout').write_text('\n'.join(['_gap','_chunks','_intrinsics',*names,'_laser_downsample','']))
    args = ['rustc',*FLAGS, f"-Clink-arg=-Wl,-order_file,{root/'layout'}",'--extern',f'controls={lib}', HERE/'time.rs',
            *[f'-Clink-arg={obj}' for obj in objects],'-o',binary]
    env = dict(GROUP=d/'group.rs',EXPECTED=d/'expected.rs',PORTABLE=w/'abi/candidate.rs')
    if name not in GROUPS:
        args[1:1]=['--cfg','vector_trial']
    if name in ('scalar','pairwise') and build==0 and order=='first':
        # The label and length remain correct but the linked first word changes.
        old = (d/'body.s').read_text()
        assert 'Lpc0:' in old
        bad = re.sub(r'(Lpc0:\n)[^\n]+',r'\1nop',old,count=1)
        (root/'bad.s').write_text(bad)
        run('clang','-c',root/'bad.s','-o',root/'bad.o')
        run(*[s if s!=f'-Clink-arg={kernel}' else f"-Clink-arg={root/'bad.o'}" for s in args],**env)
        try:
            sp.check_output([binary,'0'],stderr=sp.STDOUT,text=True)
        except sp.CalledProcessError as err:
            assert 'linked words' in err.output
        else:
            raise RuntimeError('changed link accepted')
    run(*args,**env)
    syms={line.split()[-1]:int(line.split()[0],16) for line in run('nm','-n',binary).splitlines()
          if line.endswith((' _laser_trial',' _ScaleRowDown2Box_NEON',' _intrinsics',' _chunks',' _laser_downsample'))}
    assert len(syms)==5 and (syms['_laser_trial']<syms['_ScaleRowDown2Box_NEON'])==(order=='first')
    (root/'addresses.json').write_text(json.dumps(syms))
    return binary


def main(w, repo, groups=GROUPS):
    archive(repo,YUV,w/'libyuv')
    rng=random.Random(48002)
    jobs=list(product(groups, ('first','last'), range(5)))
    rng.shuffle(jobs)
    binaries = {}
    for name,order,build in jobs:
        binaries[name,order,build]=link(w,name,order,build,4*rng.randint(1,64))
    trials=list(product(jobs,range(4)))
    rng.shuffle(trials)
    with (w/'pairs.csv').open('w') as out:
        print('schedule,order,build,process,n,round,other,left_first,reps,left_ns,right_ns',file=out)
        for (name,order,build),proc in trials:
            binary=binaries[name,order,build]
            lines=run(binary,str(43+build*5+proc)).splitlines()
            assert len(lines)==(210 if name in GROUPS else 330)
            for line in lines:
                print(name,order,build,proc,line,sep=',',file=out)
            out.flush()


if __name__=='__main__':
    main(Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve())
