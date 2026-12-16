"""Reproduce the Tools receipt in the caller's Cargo target directory."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import sys

home = Path(__file__).resolve().parents[1]
core = Path(os.environ.get('TOOLS_CORE', home.parent))
oracle = home/'oracle'
laser = os.environ['LASER']
mode = sys.argv[1]
commands = []
target = Path(os.environ['CARGO_TARGET_DIR'])


def run(*args, cwd=None):
    cmd = ' '.join(map(str, args)).replace(laser, 'laser').replace(str(home), '$TOOLS')
    cmd = re.sub(r'(-Ldependency=\S+ )+', '[Cargo dependency paths] ', cmd)
    commands.append(cmd.replace(str(target), '$CARGO_TARGET_DIR'))
    p = subprocess.run(args, text=True, stdout=subprocess.PIPE, cwd=cwd)
    if p.returncode:
        print(cmd, p.stdout[-3000:], file=sys.stderr)
        raise SystemExit(p.returncode)
    return p.stdout


from fixed import tests, replay
import extended, fixed
from extended import library, verify
fixed.library=library

def build():
    Path('tools.lsrk').write_text(library())
    stats = {}
    for arch in ['native64','wasm32']:
        flag = '--target='+arch
        report = json.loads(run(laser,'verify','tools.lsrk','--lean',flag,'--json'))
        assert report['ok'] and report['lean_certify_ok'] and report['verification_mode']=='lean4'
        n = report['lean_approved_sites']
        stats[arch] = dict(approved=n,residual=report['lean_total_sites']-n)
        args = ['--emit-abi','abi','--static-lib','libtools.a'] if arch=='native64' else ['-o','tools.wasm']
        run(laser,'build','tools.lsrk','--release','--lean',flag,*args)
    print(stats,flush=True,file=sys.stderr)
    return stats


def dependencies(game):
    artifacts = run('cargo','build','--offline','--locked','--message-format=json','-p','exact-game-core','-p','exact-game-drift',cwd=game)
    paths = sorted({Path(f).parent for line in artifacts.splitlines() for f in json.loads(line).get('filenames',[])})
    return paths


def generated():
    paths=dependencies(Path(os.environ['RUST_TREE'])/'game')
    Path('generated.rs').write_text((oracle/'generated.rs').read_text())
    run('rustc','--edition=2021','-O','-Cdebug-assertions=yes','-Coverflow-checks=yes',
        '--extern',f'exact_game_core={target}/debug/libexact_game_core.rlib',
        *[f'-Ldependency={d}' for d in paths],'-Lnative=.','-lstatic=tools','generated.rs','-o','generated')
    result=json.loads(run('./generated',*(['4096'] if mode=='sample' else [])))
    print(result,flush=True)
    if mode!='sample': assert result['per_entry']>=1_000_000 and result['tags']==256
    return result


def harvest():
    game = Path(os.environ['RUST_TREE'])/'game'
    paths = dependencies(game)
    for file in ('games/mod.rs','tools.rs','content_difference.rs'):
        out=Path(file)
        out.parent.mkdir(exist_ok=True)
        out.write_text((game/'core/tests'/file).read_text())
    with Path('content_difference.rs').open('a') as f:
        f.write((oracle/'content.rs').read_text())
    with Path('tools.rs').open('a') as f:
        f.write((oracle/'observations.rs').read_text())
    Path('stock.rs').write_text('mod games; mod tools; mod content_difference;\n'+(oracle/'stock.rs').read_text().replace('fn main() {','fn main() { tools::harvest(); content_difference::harvest();'))
    os.environ['CARGO_PKG_NAME']='exact-game-core'
    run('rustc','-Adead_code','-Aunused_imports','-Aunused_macros','--extern',f'exact_game_drift={target}/debug/libexact_game_drift.rlib','--edition=2021','-O','-Cdebug-assertions=yes','-Coverflow-checks=yes',
        '--extern',f'exact_game_core={target}/debug/libexact_game_core.rlib',
        *[f'-Ldependency={d}' for d in paths],'stock.rs','-o','stock')
    actual = run('./stock')
    Path('stock.tsv').write_text(actual)
    if mode=='harvest': sys.exit()
    assert actual and actual == (oracle/'stock.tsv').read_text()


def seeds():
    count = 0
    for line in (oracle/'seeds.tsv').read_text().splitlines():
        file, old, new, family = line.split('\t')
        body = (home/file).read_text()
        assert body.count(old)==1, line
        from filter import select
        base=select(tests(),file.split(".")[0])
        src=base.replace(old,new)
        assert src!=base
        Path('fault.lsrk').write_text(src)
        cmd = [laser,'test','fault.lsrk','--json']
        commands.append('laser test fault.lsrk --json ('+file+' '+family+')')
        p = subprocess.run(cmd, text=True, stdout=subprocess.PIPE)
        r = json.loads(p.stdout)
        assert p.returncode==1 and not r['ok'] and not r['entry_errors'] and r['failed']>0, line
        count+=1
    return count


def vendor():
    base=core.parents[1]/'base/snapshot'
    snap=max(p for p in base.iterdir() if p.name.isdigit())
    for directory,reference in (('base',snap),('game/data',core.parent/'data')):
        for path in (home/'vendor'/directory).glob('*.lsrk'):
            assert path.read_bytes()==(reference/path.name).read_bytes(),path
    run(sys.executable,'-B',oracle/'project.py')
    print('Compared vendor with Game Data and base',snap.name,flush=True)
    return snap.name


def integrated():
    print(run('bash',oracle/'adapter/test.sh',oracle),flush=True)
    summary={}
    for package in ('exact-game-core','exact-game-scenario'):
        log=Path(package+'.log').read_text()
        totals=re.findall(r'^test result: ok\. (\d+) passed; 0 failed; (\d+) ignored; 0 measured; 0 filtered out;',log,re.M)
        assert totals and 'FAILED' not in log and len(totals)==log.count('test result:')
        summary[package]=dict(passed=sum(int(p) for p,_ in totals),ignored=sum(int(i) for _,i in totals),suites=len(totals))
    print(run(sys.executable,'-B',oracle/'adapter/integration.py'),flush=True)
    control=json.loads(Path('controls.json').read_text())
    assert control['live']>=256
    summary.update(live=control['live'],controls=control['omissions'],omissions=len(control['omissions']),stock_substitutions=len(control['omissions']),
                   assigned=len(control['hits']),focused=len(control['inputs']))
    return summary


if mode in ('generated','sample'):
    generated()
    sys.exit()
if mode=='seeds':
    print(seeds())
    sys.exit()
if mode=='mutation':

    replay(True)
    sys.exit()
if mode=='replay':
    replay()
    sys.exit()
if mode=='bench':
    from bench import measure
    build()
    measure(run,oracle)
    sys.exit()
if mode=='integrated':
    print(integrated())
    sys.exit()
if mode=='harvest': harvest()
assert mode in ('check','build')
def compiler_pair():
    def digest(name):
        return hashlib.sha256(Path(os.environ[name]).read_bytes()).hexdigest()
    return dict(binary_sha256=digest('LASER'),lean_checker_sha256=digest('LASER_LEAN_CHECK'))

pair=compiler_pair()
snapshot=vendor()
lean=build()
if mode=='build':
    sys.exit()
pin=re.search(r'Exact3 .([0-9a-f]{40})', (core.parents[1]/'PORTING.md').read_text())[1]
assert os.environ.get('EXACT3_PIN',pin)==pin
receipt = dict(host=platform.platform(),compiler_pin=re.search('git=([0-9a-f]{40})',run(laser,'--version'))[1],
               exact3_pin=pin,rustc=run('rustc','--version').strip())
receipt.update(pair)
receipt['rungs'] = {'1':dict(lean=lean,commands=commands.copy(),base=snapshot)}
commands.clear()
harvest()
import fixed
fixed.commands=commands
n=replay()
assert json.loads(Path('tests.json').read_text())['entry_errors']==0
extra=extended.test()
result=generated()
targeted=seeds()
print(targeted,'seeded faults refused',flush=True)
receipt['rungs']['2'] = dict(owners=extra,mutations=targeted,commands=commands.copy(),three_arm=n,wasm=n,
                             vectors=len((oracle/'stock.tsv').read_text().splitlines()),generated=result)
commands.clear()
receipt['rungs']['3']=dict(integrated(),commands=commands.copy())

receipt['rungs']['2']['sweeps']=verify()
assert pair==compiler_pair()
(home/'evidence.json').write_text(json.dumps(receipt,indent=2)+'\n')
