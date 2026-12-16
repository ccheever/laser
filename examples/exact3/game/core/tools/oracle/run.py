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


def library():
    files = [core/f for name in ['base/join','base/data.join'] for f in (core/name).read_text().splitlines()]
    files += [core/'saves'/p for p in ['head.lsrk','parse.lsrk','plan.lsrk']]
    return '\n'.join(f.read_text() for f in files).replace('@export_abi\n','') + '\n' + '\n'.join(
        (home/f).read_text() for f in (home/'join').read_text().splitlines())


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


def harvest():
    game = Path(os.environ['RUST_TREE'])/'game'
    artifacts = run('cargo','build','--offline','--locked','--message-format=json','-p','exact-game-core','-p','exact-game-drift',cwd=game)
    paths = sorted({Path(f).parent for line in artifacts.splitlines() for f in json.loads(line).get('filenames',[])})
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


def lit(s):
    return 'b"'+''.join(chr(b) if 32<=b<127 and b not in (34,92) else f'\\x{b:02x}' for b in s.encode())+'"'


def tests():
    src = [library(), (oracle/'cases.lsrk').read_text()]
    for i, line in enumerate((oracle/'stock.tsv').read_text().splitlines()):
        kind,*args = line.split('\t')
        from vectors import case
        src.append(f'pub fn test_gc_tools_{kind}_{i}() -> bool:')
        src.extend('\t'+stmt for stmt in case(kind,args,lit))
    return '\n'.join(src)+'\n'


def replay(mutant=False):
    src = tests()
    if mutant:
        from filter import select
        src=select(src,os.environ['SUBJECT'])
    count = src.count('pub fn test_gc_tools_')
    assert count>0
    if not mutant:
        Path('tests.lsrk').write_text(src)
        log = run(laser,'test','tests.lsrk','--json')
        Path('tests.json').write_text(log)
        report = json.loads(log)
        assert report['ok'] and report['passed']==count and report['test_report_version']==2
        entry, = report['entries']
        assert entry['status']=='complete' and entry['path']=='tests.lsrk'
        assert len(entry['tests'])==count and all(x['status']=='passed' for x in entry['tests'])
        print(count,'three-arm cases passed',flush=True)
    Path('wasm.lsrk').write_text(src.replace('pub fn test_gc_tools_', '@export_abi\npub fn test_gc_tools_'))
    run(laser,'build','wasm.lsrk','--target=wasm32','--dev' if mutant else '--release','--lean','-o','tests.wasm')
    print(run('node',oracle/'wasm.mjs',str(count)),flush=True)
    return count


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
if mode=='harvest': harvest()
lean = build()
if mode=='build':
    sys.exit()
receipt = dict(host=platform.platform(),compiler_pin=re.search('git=([0-9a-f]{40})',run(laser,'--version'))[1],
               exact3_pin=os.environ['EXACT3_PIN'],rustc=run('rustc','--version').strip())
receipt['rungs'] = {'1':dict(lean=lean,commands=commands.copy())}
commands.clear()
harvest()
n = replay()
receipt['rungs']['2'] = dict(mutations=seeds(),commands=commands,three_arm=n,wasm=n,vectors=len((oracle/'stock.tsv').read_text().splitlines()))
(home/'evidence.json').write_text(json.dumps(receipt,indent=2)+'\n')
