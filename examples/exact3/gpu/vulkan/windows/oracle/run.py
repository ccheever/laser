"""Preserve the lead's original two-export unit for targeted.py and wasm_replay.py."""
import csv
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

root = Path.cwd()
sys.path.insert(0, str(root.parent / 'oracle'))
import fault_run as faults

bench = sys.argv[1:] == ['bench']
if bench:
    sys.argv.pop()
import group as g

scratch = g.S / 'extended'
scratch.mkdir(exist_ok=True)
work = scratch / 'windows'
work.mkdir(exist_ok=True)
oracle = work / 'oracle'
oracle.mkdir(exist_ok=True)
(oracle/'measure.in').unlink(missing_ok=True)
shared = scratch / 'oracle'
shared.mkdir(exist_ok=True)
shutil.copyfile('../oracle/compare.in', shared / 'compare.in')
units = Path('join.txt').read_text().splitlines()
files = {p: Path(p).read_bytes() for p in units}
imports = {}
for name in ['shared', 'shared/view_lease', 'shared/swapchain']:
    path = Path('..', name + '.lsrk')
    imports[path.name] = path.read_bytes()
    (scratch / path.name).write_bytes(path.read_bytes())

def campaigns(old):
    results = {}
    for unit in units[1:]:
        key = 'windows/' + Path(unit).stem
        inputs = {**files, **imports, 'tests': faults.test_exports((scratch/'tests').read_bytes()),
                  'wasm.cjs': Path('../oracle/wasm.cjs').read_bytes()}
        cmds = faults.commands("cat " + " ".join(units) + " tests > mutated.lsrk && ")
        prior = old.get(unit)
        if prior and faults.matches(key, prior, inputs, cmds):
            faults.reuse(key, prior)
            results[unit] = prior
            continue
        result, bad = faults.campaign(key, unit, inputs, cmds)
        justified = []
        table = Path('mutation-survivors.tsv')
        if table.exists():
            with table.open() as f:
                justified = [(r['line'],r['was'],r['became']) for r in csv.DictReader(f,delimiter='\t')
                             if r['file']==unit and r['reason'].strip()]
        assert sorted(justified)==sorted((r['line'],r['was'],r['became']) for r in bad), bad
        result['equivalent'] = bad
        results[unit] = result
    return results

save = Path('evidence.json')
old = json.loads(save.read_text()) if save.exists() else {}
if not bench:
    g.main()
    if g.mode!='test':
        baseline = json.loads(save.read_text())
        save.write_text(json.dumps(old,indent=2)+'\n')
g.S = scratch
g.commands = []
(work/'windows.lsrk').write_bytes(b'\n'.join(files.values()))
for name in ['stage.py','config.in']:
    shutil.copyfile('oracle/'+name, oracle/name)
(oracle/'guards.lsrk').write_bytes(Path('oracle/guards.lsrk').read_bytes()+Path('oracle/extra.lsrk').read_bytes())
(oracle/'config.in').write_bytes(Path('oracle/config.in').read_bytes()+Path('oracle/extra.in').read_bytes())
vectors = Path('oracle/extended.vectors')
if vectors.exists():
    shutil.copyfile(vectors,oracle/'vectors')
os.chdir(work)
lean, entries = g.build()
if bench:
    # Use uninstrumented bindings so the timed call never checks GV_BYPASS.
    g.run(['rustc','--edition=2024','--crate-type=rlib','--crate-name','bridge',scratch/'abi/unit.rs',
           '-L',f'native={scratch}','-lstatic=unit','-o',scratch/'libbridge.rlib'],'plain')
    shutil.copyfile(root/'oracle/bench.in',oracle/'measure.in')
    os.environ['GV_BENCH']='1'
    try:
        g.native([])
    finally:
        (oracle/'measure.in').unlink()
    exe = next(r['executable'] for r in map(json.loads,(scratch/'cargo.log').read_text().split('\n\n')[0].splitlines()) if r.get('executable') and r['target']['name']=='gv_windows')
    print('pair,lang,calls,ns,sum,peak_rss_bytes')
    for i in range(7):
        seen = set()
        for lang in (['Rust','K'] if i%2==0 else ['K','Rust']):
            sample = scratch.parent/'sample'
            sample.unlink(missing_ok=True)
            p = subprocess.Popen([exe,'--exact','windows::benchmark'],env={**os.environ,'GV_LANG':lang},stdout=subprocess.DEVNULL)
            _,status,r = os.wait4(p.pid,0)
            p.returncode = os.waitstatus_to_exitcode(status)
            assert p.returncode==0
            ns,total = sample.read_text().split(',')
            seen.add(total)
            print(i,lang,500000,ns,total,r.ru_maxrss*(1 if sys.platform=='darwin' else 1024),sep=',')
        assert len(seen)==1
    sys.exit()
native = g.native(entries)
if g.mode=='record':
    shutil.copyfile(oracle/'vectors',root/vectors)
replay = g.replay(entries)
os.chdir(root)
portable = scratch/'portable.lsrk'
portable.write_bytes(faults.test_exports((scratch/'replay.lsrk').read_bytes()))
g.run([g.laser,'build',portable,'--target=wasm32','--release','--lean','-o',scratch/'portable.wasm'],'wasm')
count = int(g.run(['node','../oracle/wasm.cjs',scratch/'portable.wasm'],'node'))
assert count==replay['tests']
if g.mode!='test':
    sweeps = campaigns(old.get('extended',{}).get('mutations',{}))
    baseline['extended'] = dict(lean=lean,native=native,replay=replay,wasm=count,
                                mutations=sweeps,commands=g.commands)
    save.write_text(json.dumps(baseline,indent=2)+'\n')
