"""@ref LLP 0048.006#revision — replay each body and check the linked trials."""
from itertools import product
import json
from pathlib import Path
import random
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent/'box'))
from run import run, archive, prepare, FLAGS, YUV
from results import preserve


# The first in each list was frozen before timing.
KERNELS = {
    'tile': ('transpose', [
        ('unsupported','37b8978c785f6328660c80e332877ce9b2c0ce068c2c664d6cf2d241a31dfc5d'),
        ('linear','d37bb9f329cc8ad2379418726d6e77d8e2ecd2b7e7d0d2223056c3b9c5fee859'),
        ('packed','93dff48ea917502a2b11b8e00881dd8012da827aadf86d0a0d6d3e3d2f68bb0e')]),
    'opaque': ('opaque', [
        ('opaque','5db627b6a5af32133990cdf6ac7e50ab71fee8eac3ec5249de301a8c0415661c'),
        ('group','1ee01852f6eed87d28c5496442508e394a0f41d945b84e1ca8e2fb778d0bdd0f')]),
}


# Exploratory follow-up. Compare two low-first pair stores against
# the original high-first listing without modifying the first series.
FORWARD = {
    'tile': ('transpose', [
        ('forward','35c3bb419b5c8effc8d17a186d4e60985d6bcc1f45693ecc0c88988b0eb1e7a2'),
        ('split','65080c7c05c8d01f863b87f89c522d12727d77a0d389ae3f0d81679979e219fb'),
        KERNELS['tile'][1][0]])
}


def setup(root, tag, series):
    rgb = tag == 'opaque'
    folder = HERE if rgb else HERE.parent/'tile'
    laser = root/'build/release/laser'
    work = root/tag
    work.mkdir()
    source = folder/(tag+'.lsrk')
    caller, bodies = series[tag]
    (work/'inputs').write_text(run(sys.executable, '-B', folder/'oracle.py'))
    for i,(name,digest) in enumerate(bodies):
        listing = folder/(name+'.lsrm')
        result = json.loads(run(laser, 'test-region', source, listing, '--replay', work/'inputs',
                                '--exact-body', '--caller', caller, '--json'))
        assert result['passed'] and result['direct_site_checked']
        assert result['test_only'] and not result['proved'] and not result['selectable']
        assert result['cases'] == result['expected_cases'] == (170 if rgb else 73)
        assert result['cases_without_calls'] == (68 if rgb else 37)
        assert result['direct_leaf_blake3'] == digest
        (work/(name+'.json')).write_text(json.dumps(result,indent=2))
        symbol = ['primary','secondary','prior'][i]
        run(root/'render',source,listing,digest,caller,cwd=work)
        asm = (work/'body.s').read_text().replace('_laser_trial','_'+symbol)
        asm = asm.replace('_trial_begin','_'+symbol+'_begin').replace('_trial_end','_'+symbol+'_end')
        # Discard the separately exported capture trampoline after the extent.
        end = '_'+symbol+'_end:\n'
        assert asm.count(end) == 1
        (work/(symbol+'.s')).write_text(asm.split(end)[0]+end)
        (work/'expected.rs').rename(work/(symbol+'.rs'))
        run('clang','-c',work/(symbol+'.s'),'-o',work/(symbol+'.o'))
        print(tag, name, result['direct_linked_words'], digest, flush=True)
    run(laser, 'build', source, '--release', '--lean', '--emit-abi', work/'abi',
        '--static-lib', work/'abi/libk.a')
    if rgb:
        y = root/'libyuv'
        for s in ['row_neon64','row_any','row_common']:
            run('clang++','-O3','-mcpu=native','-I',y/'include','-c',y/'source'/(s+'.cc'),
                '-o',work/(s+'.o'))


def link(root, tag, order, build, pad, single):
    rgb = tag == 'opaque'
    w = root/tag
    d = w/f'{order}{build}'
    d.mkdir()
    bodies = ['primary','secondary',*(['row_neon64','row_any','row_common'] if rgb else ['prior'])]
    entry = '_RGB24ToARGBRow_NEON' if rgb else '_prior'
    names = ['_primary','_secondary',entry,'_neon','_double',
             '_laser_opaque' if rgb else '_laser_transpose']
    if order == 'last':
        names.reverse()
    (d/'layout').write_text('\n'.join(['_gap',*names,'']))
    (d/'gap.s').write_text('.text\n.globl _gap\n.no_dead_strip _gap\n_gap:\n.space %d\n'%pad)
    run('clang','-c',d/'gap.s','-o',d/'gap.o')
    objects = [d/'gap.o',*[w/(s+'.o') for s in bodies],w/'abi/libk.a']
    binary = d/'bench'
    run('rustc',*FLAGS, *(['--cfg','rgb'] if rgb else []),
        *(['--cfg','single'] if single else []),HERE/'bench.rs',
        f"-Clink-arg=-Wl,-order_file,{d/'layout'}",'-Clink-arg=-Wl,-dead_strip',
        *[f'-Clink-arg={obj}' for obj in objects],'-o',binary,
        WORK=w,PORTABLE=w/'abi'/(tag+'.rs'))
    syms = [line for line in run('nm','-n',binary).splitlines()
            if line.split() and line.split()[-1] in names]
    assert [line.split()[-1] for line in syms]==names, syms
    (d/'symbols').write_text('\n'.join(syms)+'\n')
    return binary


def measure(root, series, single=False):
    def count(tag):
        return (12 if tag == "opaque" else 10)*6 if single else 110
    rng = random.Random(48006)
    jobs = list(product(series, ('first','last'), range(5)))
    rng.shuffle(jobs)
    binaries = {job:link(root,*job,4*rng.randint(1,64),single) for job in jobs}
    trials = list(product(jobs,range(4)))
    rng.shuffle(trials)
    for tag in series:
        (root/tag/'raw.csv').write_text('mode,order,build,proc,n,r,arm,first,reps,x,y\n')
    for (tag,order,b),p in trials:
        rows = run(binaries[tag,order,b],str(137+b*4+p)).splitlines()
        assert len(rows)==count(tag)*6
        with (root/tag/'raw.csv').open('a') as out:
            for line in rows:
                mode,end = line.split(',',1)
                print(mode,order,b,p,end,sep=',',file=out)
    for tag in series:
        preserve(root/tag/'raw.csv',root/(tag+'.csv'),count(tag)*40)


if __name__=='__main__':
    import argparse
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('work', type=Path)
    p.add_argument('libyuv', type=Path)
    p.add_argument('revision', nargs='?', default='HEAD')
    p.add_argument('--forward', action='store_true')
    p.add_argument('--single', action='store_true', help='follow-up with single-group inline Rust')
    args = p.parse_args()
    root,repo,revision = args.work.resolve(),args.libyuv.resolve(),args.revision
    series = FORWARD if args.forward else KERNELS
    root.mkdir()
    if not args.forward:
        archive(repo,YUV,root/'libyuv')
    prepare(root,revision,build_box=False)
    for name in series:
        setup(root,name,series)
    measure(root,series,args.single)
