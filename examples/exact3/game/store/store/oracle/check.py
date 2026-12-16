"""Stage the lead's entire join in scratch. Only publish our own evidence."""
from pathlib import Path
import json
import os
import platform
import re
import shutil
import subprocess
import sys

here = Path.cwd()
env = os.environ
rust = Path(env.get('RUST_TREE') or (Path(env['LANE_ROOT'])/'rust')).resolve(strict=True)
scratch = Path(env['CARGO_TARGET_DIR']).resolve().parent/'store_group'
pin = re.search(r'git=([0-9a-f]{40})', subprocess.check_output([env['LASER'], '--version'], text=True))[1]
mode = sys.argv[1:] or ['all']
env.update(RUST_TREE=str(rust), K_PIN=pin)
if not env.get('EXACT3_PIN'):
    env['EXACT3_PIN'] = subprocess.check_output(['git','-C',rust,'rev-parse','HEAD'],text=True).strip()
env['TMPDIR']=str(scratch.parent)
scratch.parent.mkdir(parents=True,exist_ok=True)
if mode==['sparse']:
    import sparse
    sparse.measure(here,scratch/'scratch',pin)
    sys.exit()
if mode not in (['audit'],['all'],['slice'],['vectors'],['bench'],['bytes'],['miri']):
    raise SystemExit('expected slice, vectors, bytes, miri, audit, sparse, bench or no argument')
if mode==['audit']:
    import sweep
    env.setdefault('LANE_ROOT',str(scratch))
    sweep.check(here,scratch.parent,pin,True)
    sys.exit()
if mode in (['bytes'],['miri']):
    name = 'bytecheck' if mode==['bytes'] else 'miri'
    subprocess.run([sys.executable,'-B',f'oracle/{name}.py'],check=True)
    sys.exit()
if mode==['all']:
    import cases
    import sweep
    from finish import finish
    import seeded
    env.setdefault('LANE_ROOT',str(scratch))
    audit=sweep.check(here,scratch.parent,pin)
    cases.stock(rust, Path(env['CARGO_TARGET_DIR']).resolve(), scratch.parent/'stock.log')
    for name in ['bytecheck','miri']:
        subprocess.run([sys.executable,'-B',f'oracle/{name}.py'],check=True)
if mode == ['bench']:
    import bench
    bench.measure(here, scratch/'bench', pin)
    sys.exit()
layout = scratch/'laser/examples/exact3'
crate = layout/'game/store'
work = scratch/'scratch'
work.mkdir(parents=True, exist_ok=True)
if crate.exists():
    shutil.rmtree(crate)
shutil.copytree(here.parent, crate, ignore=shutil.ignore_patterns('__pycache__'))
for link, target in [(scratch/'rust', rust), (layout/'base', here.parents[2]/'base')]:
    if link.is_symlink():
        link.unlink()
    link.symlink_to(target.resolve(strict=True), target_is_directory=True)
os.chdir(crate)
env.update(LANE_ROOT=str(scratch), STORE_STAGED='1', TMPDIR=str(work), K_PIN=pin,
           CARGO_TARGET_DIR=str(work/'target'))
sys.path[0] = str(crate/'oracle')
import run
import local
import extra

if mode in (['vectors'], ['slice']):
    extra.modules(work)
    groups = work/'groups.rs'
    groups.write_text('\n'.join(l for l in groups.read_text().splitlines()
                                if 'observe_store' in l or l.startswith(('fn ', '}')))+'\n')
    raw = run.run('cargo', 'run', *run.cargo, '--quiet', '--bin', 'store-groups')
    if mode == ['vectors']:
        print(raw, end='')
        sys.exit()
    assert raw == Path('store/oracle/vectors.csv').read_text()
    source, replay, counts = local.program('store')
    unit = work/'slice.lsrk'
    unit.write_text(source+'\n'+replay)
    run.work = work
    result = json.loads(run.run(run.laser, 'test', unit, '--json'))
    assert result['ok'] and result['passed'] == len(counts)
    assert [e['status'] for e in result['entries']] == ['complete']
    report = dict(compiler_pin=pin, rust_pin=env['EXACT3_PIN'], host=platform.platform(),
                  rustc=run.run('rustc','--version').strip(), vectors=counts, tests=result,
                  proof=run.verify(unit, 'native64'), commands=run.steps)
    (here/'slice.json').write_text(json.dumps(report, indent=2).replace(str(scratch),'$LANE_ROOT')+'\n')
    print(counts, report['proof'])
elif mode == ['all']:
    target = Path('store/evidence.json')
    target.unlink(missing_ok=True)
    subprocess.run(['./check.sh','providers'], check=True)
    seeded.joined(run,here)
    finish(here, rust, scratch, audit)
