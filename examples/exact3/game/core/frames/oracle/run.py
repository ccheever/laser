"""Rebuild, compare with stock, replay committed inputs and check the adapter."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import subprocess as sp
import sys

oracle = Path(__file__).resolve().parent
home = oracle.parent
env = os.environ
laser = env['LASER']
mode = sys.argv[1]
output = Path.cwd()
target = Path(env['CARGO_TARGET_DIR'])
commands = {str(n): [] for n in range(1,4)}


def run(rung, *cmd, cwd=None):
    line = ' '.join(map(str,cmd))
    for value, name in [(laser,'laser'), (str(oracle),'oracle'), (str(output),'$work'),
                        (str(target),'$CARGO_TARGET_DIR')]:
        line = line.replace(value,name)
    commands[str(rung)].append(line)
    p = sp.run(cmd, text=True, cwd=cwd, stdout=sp.PIPE)
    if p.returncode:
        print(p.stdout[-3000:])
        p.check_returncode()
    return p.stdout


def pin():
    repo = Path(laser).resolve().parent
    head = sp.run(['git','-C',repo,'rev-parse','HEAD'],text=True,capture_output=True)
    if head.returncode==0:
        return head.stdout.strip()
    return env.get('COMPILER_PIN') or (Path(env['KPORT'])/'compiler-pin').read_text().strip()


def library():
    files = [home / f for f in (home/'join').read_text().splitlines()]
    return '\n'.join(f.read_text() for f in files)


def build():
    Path('frames.lsrk').write_text(library())
    stats = {}
    for arch in ['native64','wasm32']:
        flag = '--target=' + arch
        result = json.loads(run(1,laser,'verify','frames.lsrk','--lean',flag,'--json'))
        assert result['ok'] and result['lean_certify_ok'] and result['verification_mode']=='lean4'
        n = result['lean_approved_sites']
        stats[arch] = dict(approved=n,residual=result['lean_total_sites']-n)
        args = ['--emit-abi','abi','--static-lib','libframes.a'] if arch=='native64' else ['-o','frames.wasm']
        run(1,laser,'build','frames.lsrk','--release','--lean',flag,*args)
    print(stats,flush=True)
    return stats


def harvest():
    game = Path(env['RUST_TREE'])/'game'
    built=run(2,'cargo','build','--offline','--locked','--release','-p','exact-game-core','--message-format=json',cwd=game)
    paths=sorted({f'-Ldependency={Path(f).parent}' for row in built.splitlines() for f in json.loads(row).get('filenames',[])})
    release = target/'release'
    Path('order.rs').write_text((game/'core/tests/gather.rs').read_text()+'\n'+(oracle/'order.rs').read_text())
    env.update(FRAME_ABI=str(output/'abi/frames.rs'),CARGO_PKG_NAME='exact-game-core')
    run(2,'rustc','--edition=2021','-O','-Coverflow-checks=yes','-Adead_code','--extern',
        f'exact_game_core={release}/libexact_game_core.rlib',*paths,
        '-Lnative=.','-lstatic=frames','order.rs')
    del env['CARGO_PKG_NAME']
    if mode=='bench':
        print('Two overlapping ranges, 2000 repetitions\nround,rust_ns,k_ns')
        print(run(2,'/usr/bin/time','-f','peak_rss_kib=%M','./order','bench'))
        sys.exit()
    rows = run(2,'./order')
    Path('order.txt').write_text(rows)
    if mode=='harvest':
        (oracle/'order.txt').write_text(rows)
    assert rows==(oracle/'order.txt').read_text()


def replay():
    tests = []
    for i,line in enumerate((oracle/'order.txt').read_text().splitlines()):
        src, dst = map(json.loads,line.split('|'))
        n = len(src)
        body = [f'pub fn test_gc_frames_order_{i}() -> bool:',f'\tvar ids: FixedArray[u32, {max(n,1)}]=fixed_new()']
        if n>100:
            assert src==dst==list(range(n))
            body.append(f'\tfor j in 0..<{n}: ids[j]=j')
        else:
            body.extend(f'\tids[{j}]={x}' for j,x in enumerate(src))
        body += [f'\tlet result=gc_frames_order(edit ids: ids.as_mut_slice().take_mut({n}), force: false)',
                 f'\tif result.count!={len(dst)}: return false']
        if n>100:
            body += [f'\tfor j in 0..<{n}:','\t\tif ids[j]!=j: return false']
        else:
            body.extend(f'\tif ids[{j}]!={x}: return false' for j,x in enumerate(dst))
        body.append('\treturn '+('result.comparisons==0' if src==sorted(src) else 'result.comparisons>0'))
        tests.extend(body)
    Path('tests.lsrk').write_text(library()+'\n'+'\n'.join(tests)+'\n')
    log=run(2,laser,'test','tests.lsrk')
    Path('tests.log').write_text(log)
    n,m=map(int,re.search(r'(\d+)/(\d+) passed',log).groups())
    assert n==m and n>=30
    print(n,'three-arm tests passed',flush=True)
    return n


if mode=='replay':
    replay()
    sys.exit()
compiler=pin()
stats=build()
if mode=='build':
    sys.exit()
harvest()
n=replay()
result = dict(compiler_pin=compiler,exact3_pin=env.get('EXACT3_PIN') or
              (Path(env['KPORT'])/'exact3-pin').read_text().strip(), host=platform.platform(),
              rustc=run(1,'rustc','--version').strip(),
              library_sha256=hashlib.sha256(library().encode()).hexdigest(),
              rungs={'1':dict(**stats, commands=commands['1']),
                     '2':dict(tests=n,commands=commands['2'])})
assert compiler==pin()
(home/'evidence.json').write_text(json.dumps(result,indent=2)+'\n')
