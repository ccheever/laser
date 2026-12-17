"""@ref LLP 0048.002#revision-before-timing — Darwin arm64 research replay."""
import hashlib
import json
import os
from pathlib import Path
import random
import subprocess as sp
import sys

if not __debug__:
    raise RuntimeError('Use Python with assertions enabled')

HERE = Path(__file__).resolve().parent
REV = 'a1571d3bc762f070a06012b375402900f980ad0d'
YUV = 'bf53e344621b84b0f1fa9245a59e1ab4b641bf3a'
FLAGS = ['--edition=2024', '-O', '-Ctarget-cpu=native']
GROUPS = {'scalar': 1, 'packed': 4, 'word': 4, 'sixteen': 16}


def run(*args, cwd=None, **env):
    return sp.check_output(args, cwd=cwd, env={**os.environ, **env}, text=True)


def archive(repo, rev, dest):
    dest.mkdir()
    with sp.Popen(['git', 'archive', rev], cwd=repo, stdout=sp.PIPE) as p:
        sp.run(['tar','xf','-'],cwd=dest,stdin=p.stdout,check=True)
        if p.wait():
            raise RuntimeError(rev)


def prepare(w, revision=REV, *, build_box=True):
    build = w/'build'
    archive(HERE.parents[2], revision, w/'compiler')
    lines = run('cargo', 'build', '--release', '--offline', '-p', 'laser-cli',
                '--message-format=json', cwd=w/'compiler', CARGO_TARGET_DIR=build)
    libs = []
    for item in map(json.loads, lines.splitlines()):
        if item['reason'] != 'compiler-artifact':
            continue
        for file in map(Path, item['filenames']):
            if file.suffix == '.rlib':
                libs.extend(['-L', f'dependency={file.parent}', '--extern',
                             item['target']['name']+'='+str(file)])
    run('rustc', '--edition=2024', '-O', '-C', 'lto=thin', HERE/'render.rs',
        *libs, '-o', w/'render')
    os.environ['LASER_CACHE_DIR'] = str(w/'cache')
    laser = build/'release/laser'
    print('compiler binary SHA-256', hashlib.sha256(laser.read_bytes()).hexdigest(),flush=True)
    if not build_box:
        return laser
    native = w/'abi'
    status = json.loads(run(laser, 'build', HERE/'candidate.lsrk', '--release', '--lean',
                            '--emit-abi', native, '--static-lib', native/'libbox.a', '--json'))
    assert status['ok'] and '10/10 CheckIr' in (native/'candidate.rs').read_text()
    return laser


def cases(dest):
    rng = random.Random(486)
    rows = []
    for n in [*range(35), 63, 64, 65, 320, 960, 961, 1920]:
        src = [rng.randrange(256) for _ in range(4*n)]
        rows.append((src[:2*n], src[2*n:], [97]*n))
    # Every possible sum, including rounding transitions and saturation.
    all_sums = [[max(0, min(255, i-255*k)) for k in range(4)] for i in range(1021)]
    rows.append(([x for q in all_sums for x in q[:2]],
                 [x for q in all_sums for x in q[2:]], [100]*len(all_sums)))
    for x in (0, 255):
        rows.append(([x]*64, [255-x, x]*32, [33]*32))
        rows.append(([x]*64, [x]*64, [33]*32))
    for a,b,n in [(1,1,0), (3,4,2), (2,4,1), (4,4,3), (6,6,2)]:
        rows.append(([1]*a,[2]*b,[3]*n))
    with dest.open('w') as out:
        for a,b,d in rows:
            ok = len(a)==len(b)==2*len(d)
            value = [(sum(a[i:i+2])+sum(b[i:i+2])+2)//4 for i in range(0,len(a),2)] if ok else d
            arrays = lambda v: json.dumps(v,separators=(',',':'))
            print(arrays(a), arrays(b), arrays(d), '=>', int(ok), arrays(value),file=out)
    return len(rows)


def check(w, laser, groups=GROUPS, manifest='frozen.json'):
    frozen = json.loads((HERE/manifest).read_text())
    count = cases(w/'inputs.cases')
    for name, group in groups.items():
        path = w/name
        path.mkdir()
        listing = HERE/(name+'.lsrm')
        out = run(laser, 'test-region', HERE/'candidate.lsrk', listing, '--replay',
                  w/'inputs.cases', '--exact-body', '--caller', 'downsample', '--json')
        info = json.loads(out)
        for key, value in frozen[name].items():
            if info.get(key) != value:
                raise RuntimeError(f'{name} no longer matches the frozen {key}')
        assert info['passed'] and info['cases']==info['expected_cases']==count
        assert info['direct_site_checked'] and info['cases_without_calls']==5
        assert info['source_words']==info['direct_linked_words']
        print(name, count, info['direct_linked_words'], info['direct_leaf_blake3'],flush=True)
        (path/'replay.json').write_text(out)
        (path/'group.rs').write_text(str(group))
        run(w/'render', HERE/'candidate.lsrk', listing, info['direct_leaf_blake3'],cwd=path)


if __name__ == '__main__':
    work = Path(sys.argv[1]).resolve()
    work.mkdir()
    check(work, prepare(work))
