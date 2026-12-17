"""@ref LLP 0048.004#decision-rule — register program measurements on Apple Arm64."""
from pathlib import Path
import argparse
from itertools import product
import json
import random
import sys

src = Path(__file__).resolve().parent
sys.path.insert(0, str(src.parent/'box'))
from run import run, prepare, FLAGS
from results import preserve


def link(work, stereo, order, build, pad):
    root=work/f'{order}{build}'
    root.mkdir()
    config=['--cfg','stereo','--cfg','halves','--cfg','compare'] if stereo else []
    lib=root/'libcontrols.rlib'
    if work.name=='tail':
        config+=['--cfg','four']
    if work.name=='combined':
        config+=['--cfg','combined']
    run('rustc',*FLAGS,*config,'--crate-type=rlib',src/'controls.rs','-o',lib)
    (root/'gap.s').write_text('.text\n.globl _gap\n.no_dead_strip _gap\n_gap:\n.space %d\n'%pad)
    run('clang','-c',root/'gap.s','-o',root/'gap.o')
    names=['_laser_trial','_neon','_alternate','_arithmetic','_safe',
           '_laser_shape' if stereo else '_laser_transpose']
    if order=='last':
        names.reverse()
    (root/'layout').write_text('\n'.join(['_gap',*names,'']))
    binary=root/'bench'
    portable=work/'abi'/('stereo.rs' if stereo else 'tile.rs')
    run('rustc',*FLAGS,*config,src/'bench.rs','--extern',f'controls={lib}',
        f"-Clink-arg=-Wl,-order_file,{root/'layout'}",
        *[f'-Clink-arg={obj}' for obj in [root/'gap.o',work/'body.o',work/'abi/libk.a']],
        '-o',binary,EXPECTED=work/'expected.rs',PORTABLE=portable)
    syms=[line.split()[-1] for line in run('nm','-n',binary).splitlines()
          if line.split() and line.split()[-1] in names]
    assert syms==names,syms
    return binary


def setup(work, laser, render, tag, name, caller, digest):
    work.mkdir()
    stereo=tag=='stereo'
    folder=src.parent/tag
    source=folder/(tag+'.lsrk')
    listing=folder/(name+'.lsrm')
    cases=folder/('cases.py' if stereo else 'oracle.py')
    (work/'inputs').write_text(run(sys.executable,'-B',cases))
    info=json.loads(run(laser,'test-region',source,listing,'--replay',work/'inputs',
                        '--exact-body','--caller',caller,'--json'))
    assert info['direct_site_checked'] and info['cases_without_calls']==(14 if stereo else 37)
    assert info['passed'] and info['cases']==info['expected_cases']==(128 if stereo else 73)
    assert info['direct_leaf_blake3']==digest
    assert info['test_only'] and not info['proved'] and not info['selectable']
    (work/'replay.json').write_text(json.dumps(info,indent=2))
    run(render,source,listing,digest,caller,cwd=work)
    run('clang','-c',work/'body.s','-o',work/'body.o')
    run(laser,'build',source,'--release','--lean','--emit-abi',work/'abi',
        '--static-lib',work/'abi/libk.a')


LISTINGS = [
    ('stereo','stages','shape','08bf5e4b75bae3ed6e62490db191fc310a0d800fb36a4b8bf99001de2da9bb27'),
    ('tile','packed','transpose','93dff48ea917502a2b11b8e00881dd8012da827aadf86d0a0d6d3e3d2f68bb0e'),
    ('tile','tile','transpose','45f1e208cc1134ed8cb3e4d3700d5412fb121ddb683dbab4564ec71783b87029'),
]


def main(root,rev,tail,combined):
    listings=LISTINGS if not tail else [
        ('stereo','tail','shape','7a25f29c77fc52641daedc3542a9accb0a8f7010bd70c77444ed779dec8ec1df')
    ]
    if combined:
        listings=[('stereo','combined','shape','e1de10a06acaf4f674f15d65a4538223ff1344910e67a78d0b6ad4a449d612bd')]
    root.mkdir()
    laser=prepare(root,rev,build_box=False)
    rng=random.Random(48004)
    for item in listings:
        setup(root/item[1],laser,root/'render',*item)
    jobs=list(product([x[1] for x in listings],('first','last'),range(5)))
    rng.shuffle(jobs)
    binaries={(name,o,b):link(root/name,name in ('stages','tail','combined'),o,b,4*rng.randint(1,64))
              for name,o,b in jobs}
    trials=list(product(jobs,range(4)))
    rng.shuffle(trials)
    for name,_,_ in jobs:
        (root/name/'raw.csv').write_text('mode,order,build,proc,n,r,arm,first,reps,x,y\n')
    for (name,o,b),p in trials:
        rows=run(binaries[name,o,b],str(137+b*4+p)).splitlines()
        assert len(rows)==(26 if name in ('stages','tail','combined') else 10)*8*6
        with (root/name/'raw.csv').open('a') as out:
            for line in rows:
                mode,end=line.split(',',1)
                print(mode,o,b,p,end,sep=',',file=out)
    for _,name,_,_ in listings:
        preserve(root/name/'raw.csv',root/(name+'.csv'),(26 if name in ('stages','tail','combined') else 10)*8*40)


if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('work',type=Path)
    p.add_argument('revision',nargs='?',default='HEAD')
    follow=p.add_mutually_exclusive_group()
    follow.add_argument('--combined',action='store_true',help='paired and single groups with lane cleanup')
    follow.add_argument('--tail',action='store_true',help='separate exploratory single-vector schedule')
    args=p.parse_args()
    main(args.work.resolve(),args.revision,args.tail,args.combined)
