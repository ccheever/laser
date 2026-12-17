"""@ref LLP 0048.003#comparison-plan — reproduce the independent stereo trial."""
from pathlib import Path
import json
import random
import sys
import itertools

src=Path(__file__).resolve().parent
sys.path.insert(0,str(src.parent/'box'))
from run import prepare, run, FLAGS
from results import preserve


def link(work, order, build, pad, halves=False):
    root=work/f'{order}{build}'
    root.mkdir()
    lib=root/'libcontrols.rlib'
    extra=['--cfg','halves'] if halves else []
    run('rustc',*FLAGS,*extra,'--crate-type=rlib',src/'controls.rs','-o',lib)
    (root/'gap.s').write_text('.text\n.globl _gap\n.no_dead_strip _gap\n_gap:\n.space %d\n'%pad)
    run('clang','-c',root/'gap.s','-o',root/'gap.o')
    names=['_laser_trial','_neon','_safe','_laser_shape']
    if order=='last':
        names.reverse()
    (root/'layout').write_text('\n'.join(['_gap',*names,'']))
    binary=root/'bench'
    run('rustc',*FLAGS,src/'bench.rs','--extern',f'controls={lib}',
        f"-Clink-arg=-Wl,-order_file,{root/'layout'}",
        *[f'-Clink-arg={obj}' for obj in [root/'gap.o',work/'body.o',work/'audio/libaudio.a']],
        '-o',binary,EXPECTED=work/'expected.rs',PORTABLE=work/'audio/stereo.rs')
    syms=[line.split()[-1] for line in run('nm','-n',binary).splitlines()
          if line.split() and line.split()[-1] in names]
    assert syms==names,syms
    return binary


def main(work,rev,halves=False):
    work.mkdir()
    laser=prepare(work,rev,build_box=False)
    (work/'inputs').write_text(run(sys.executable,src/'cases.py'))
    source=src/'stereo.lsrk'
    listing=src/'stereo.lsrm'
    info=json.loads(run(laser,'test-region',source,listing,'--replay',work/'inputs',
                        '--exact-body','--caller','shape','--json'))
    assert info['direct_site_checked'] and info['cases_without_calls']==14
    assert info['passed'] and info['cases']==info['expected_cases']==128
    assert info['direct_leaf_blake3']=='f94dc43018a764fb267eca8c695ac67f13b1d1cca3bb7b7f0ea4eaffc9b5e9af'
    (work/'replay.json').write_text(json.dumps(info,indent=2))
    run(work/'render',source,listing,info['direct_leaf_blake3'],'shape',cwd=work)
    run('clang','-c',work/'body.s','-o',work/'body.o')
    run(laser,'build',source,'--release','--lean','--emit-abi',work/'audio',
        '--static-lib',work/'audio/libaudio.a')
    rng=random.Random(4897)
    binaries={(order,k):link(work,order,k,4*rng.randint(1,64),halves)
              for order in ('first','last') for k in range(5)}
    trials=list(itertools.product(binaries,range(4)))
    rng.shuffle(trials)
    with (work/'raw.csv').open('w') as out:
        print('mode,order,build,proc,n,r,arm,first,reps,x,y',file=out)
        for (order,k),p in trials:
            lines=run(binaries[order,k],str(121+k*4+p)).splitlines()
            assert len(lines)==360
            for line in lines:
                mode,end=line.split(',',1)
                print(mode,order,k,p,end,sep=',',file=out)
            out.flush()
    preserve(work/'raw.csv',work/('halves.csv' if halves else 'pairs.csv'))


if __name__=='__main__':
    import argparse
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('work',type=Path)
    parser.add_argument('revision',nargs='?',default='HEAD')
    parser.add_argument('--halves',action='store_true',help='use the post-review Rust control')
    args=parser.parse_args()
    main(args.work.resolve(),args.revision,args.halves)
