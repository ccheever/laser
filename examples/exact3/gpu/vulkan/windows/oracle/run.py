"""Preserve the lead's original two-export unit for targeted.py and wasm_replay.py."""
import csv
import re
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

root = Path.cwd()
sys.path.insert(0, str(root.parent / 'oracle'))
import fault_run as faults
import challenges

focus = sys.argv[2:] if sys.argv[1:2]==['focus'] else []
if focus:
    del sys.argv[1:]
bench = sys.argv[1:] == ['bench']
linked = sys.argv[1:] == ['link']
if bench or linked:
    sys.argv.pop()
import group as g

scratch = g.S / ('focus' if focus else 'linked' if linked else 'extended')
scratch.mkdir(exist_ok=True)
work = scratch / 'windows'
work.mkdir(exist_ok=True)
oracle = work / 'oracle'
oracle.mkdir(exist_ok=True)
(oracle/'measure.in').unlink(missing_ok=True)
shared = scratch / 'oracle'
shared.mkdir(exist_ok=True)
(shared/'compare.in').write_text(challenges.compare_source(Path('../oracle/compare.in').read_text()))
units = Path('join.txt').read_text().splitlines()
files = {p: Path(p).read_bytes() for p in units}
imports = {}
for name in ['shared', 'shared/view_lease','shared/swapchain','shared/format_properties','shared/native_result','shared/context','shared/encoder','shared/presentation','shared/display_update']:
    path = Path('..', name + '.lsrk')
    imports[path.name] = path.read_bytes()
    (scratch / path.name).write_bytes(path.read_bytes())
imports['surface.lsrk']=Path('../shared/surface.lsrk').read_bytes()
(scratch/'surface.lsrk').write_bytes(imports['surface.lsrk'])

def join():
    lines = b'\n'.join(files.values()).splitlines(True)
    headers = {}
    for line in lines:
        if line.startswith(b'from '):
            module, names=line.strip().split(b' import ')
            headers.setdefault(module,{}).update(dict.fromkeys(names.split(b', ')))
    return b''.join(module+b' import '+b', '.join(names)+b'\n' for module,names in headers.items())+b''.join(line for line in lines if not line.startswith(b'from '))

def campaigns(old):
    results = {}
    for unit in units[1:]:
        key = 'windows/' + Path(unit).stem
        names = re.findall(rb'pub fn (gv_\w+)\(', files[unit])
        blocks = re.split(rb'(?m)(?=^(?:pub )?fn )',(scratch/'tests').read_bytes())
        tests = b''.join(b for b in blocks if b.startswith(b'fn gv_word') or any(n in b for n in names))
        assert all(b'test_'+n+b'_' in tests for n in names)
        deps = {'surface.lsrk':['windows.lsrk'],'window.lsrk':['effects.lsrk'],'draw.lsrk':['effects.lsrk'],'xlib.lsrk':['effects.lsrk']}.get(unit,[])
        if b'gv_windows_outcome(' in files[unit] and unit!='route.lsrk':
            deps=['route.lsrk']
        if unit=='queries.lsrk':
            deps=['live.lsrk','route.lsrk']
        inputs = {k:files[k] for k in [unit,*deps]}
        inputs.update({p:v for p,v in imports.items() if p.encode() in b''.join(inputs.values())})
        if 'native_result.lsrk' in inputs:
            inputs['shared.lsrk']=imports['shared.lsrk']
        inputs['tests'] = faults.test_exports(tests)
        inputs['wasm.cjs'] = Path('../oracle/wasm.cjs').read_bytes()
        cmds = faults.commands("cat " + " ".join([*deps,unit] if unit in ("window.lsrk","draw.lsrk","xlib.lsrk") else [unit,*deps]) + " tests > mutated.lsrk && ")
        if 'route.lsrk' in deps:
            group=' '.join([unit,*deps])
            cmds = faults.commands(f"(grep -h '^from ' {group} | sort -u && grep -hv '^from ' {group} && cat tests) > mutated.lsrk && ")
        cache = scratch/(unit+'.json')
        prior = json.loads(cache.read_text()) if cache.exists() else old.get(unit)
        if prior and faults.matches(key, prior, inputs, cmds):
            faults.reuse(key, prior)
            result, bad = prior, prior['equivalent']
        else:
            result, bad = faults.campaign(key, unit, inputs, cmds)
            # Save raw outcomes even when a new survivor still needs review.
            # The adjudication below applies equally to fresh and saved rows.
            result['equivalent'] = bad
            cache.write_text(json.dumps(result))
        justified = []
        table = Path('mutation-survivors.tsv')
        if table.exists():
            with table.open() as f:
                justified = [(r['line'],r['was'],r['became']) for r in csv.DictReader(f,delimiter='\t')
                             if r['file']==unit and r['reason'].strip()]
        assert sorted(justified)==sorted((r['line'],r['was'],r['became']) for r in bad), bad
        results[unit] = result
    return results

save = Path('evidence.json')
old = json.loads(save.read_text()) if save.exists() else {}
if not bench and not linked and not focus:
    g.main()
    if g.mode!='test':
        baseline = json.loads(save.read_text())
        save.write_text(json.dumps(old,indent=2)+'\n')
g.S = scratch
g.commands = []
(work/'windows.lsrk').write_bytes(join())
for name in ['stage.py','config.in','lifetime.in','timing.in']:
    shutil.copyfile('oracle/'+name, oracle/name)
(oracle/'guards.lsrk').write_bytes(Path('oracle/guards.lsrk').read_bytes()+Path('oracle/extra.lsrk').read_bytes())
sources = ['config','wsi','extra','chain','sync','drawer','draw','xlib','fixtures','parts','owners','delivery']
adapter,controls=challenges.instrument((root/'oracle/adapter/rotation.in').read_text())
adapter=adapter.replace('// FIXTURE CONSTANTS',(root/'oracle/challenges.in').read_text())
(oracle/'config.in').write_bytes(b''.join(Path('oracle',name+'.in').read_bytes() for name in sources).replace(b'// HISTORY',Path('oracle/history.in').read_bytes())+adapter.encode())
vectors = Path('oracle/extended.vectors')
if vectors.exists():
    shutil.copyfile(vectors,oracle/'vectors')
os.chdir(work)
source = (work/'windows.lsrk').read_text()
(scratch/'unit.lsrk').write_text(source)
if linked:
    build = scratch.parent/'link/build'
    binding=(build/'abi/vulkan.rs').read_text()
    shutil.copyfile(build/'libvulkan.a',scratch/'libunit.a')
else:
    report = g.run([g.laser,'build',scratch/'unit.lsrk','--release','--lean','--emit-abi',scratch/'abi',
                    '--static-lib',scratch/'libunit.a'],'lean')
    approved,total=map(int,re.search(r'LEAN (\d+)/(\d+)',report).groups())
    lean=dict(approved=approved,total=total,residual=total-approved,sha256=faults.digest(source.encode()))
    binding=(scratch/'abi/unit.rs').read_text()
entries=re.findall(r'(?m)^pub fn (gv_\w+)\(',source)
assert all('pub fn '+name+'(' in binding for name in entries)
assert os.environ['K_PIN'][:12] in binding.splitlines()[0]
assert entries and len(entries)==source.count('@export_abi')
if not bench:
    for entry in entries:
        pos=binding.index('{',binding.index('pub fn '+entry+'('))+1
        end=binding.index('Ok(out_ret)',pos)
        binding=binding[:end]+f'if std::env::var("GV_PROBE").as_deref()==Ok("{entry}"){{{{out_ret^=1;}}}}\n'+binding[end:]
        binding=binding[:pos]+f'\n    if std::env::var("GV_BYPASS").as_deref()==Ok("{entry}"){{return Ok(0)}}\n'+binding[pos:]
    (scratch/'bridge.rs').write_text(challenges.challenge(binding))
    g.run(['rustc','--edition=2024','--crate-type=rlib','--crate-name','bridge',scratch/'bridge.rs',
           '-L',f'native={scratch}','-lstatic=unit','-o',scratch/'libbridge.rlib'],'bridge')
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
if focus:
    # Limit development runs to named Rust tests. Never publish their results.
    g.mode='record'
    run=g.run
    def selected(args,name,*rest,**kwargs):
        if name=='native': args=[*args,*focus]
        return run(args,name,*rest,**kwargs)
    g.run=selected
    g.native([])
    names=sorted({json.loads(line)[0] for line in (oracle/'vectors').read_text().splitlines()})
    (oracle/'guards.lsrk').write_text('')
    print(g.replay(names))
    sys.exit()
def boundary_calls():
    # Check the pin itself for the case list. Projection through the old
    # scalar result alone cannot establish replay of the release histories.
    source = (g.rust/'gpu/vulkan/tests/support/surface_boundary.rs').read_text()
    cases = re.findall(r'(?m)^#\[test\]\nfn (\w+)\(', source)
    assert cases and len(cases)==source.count('#[test]')
    labels=(scratch/'called').read_text().splitlines()
    vectors=(scratch/'vectors').read_text().splitlines()
    assert len(labels)==len(vectors)
    routes={case:set() for case in cases}
    for label, line in zip(labels,vectors):
        case=label.rsplit('::',1)[-1]
        if label=='windows::fixtures::boundary::'+case and case in routes:
            routes[case].add(json.loads(line)[0])
    for case, calls in routes.items():
        assert calls & {'gv_windows_release','gv_windows_status','gv_windows_wait'}, case
    return {name:sorted(calls) for name,calls in routes.items()}

native = g.native(entries)
native['export_substitutions_refused']=challenges.verify_exports(g,scratch,entries)
native['boundary_cases']=boundary_calls()
native['rust_substitutions_refused']=challenges.verify(g,scratch,controls)
native['adapter_controls'] = native.pop('rust_controls')
assert len(native['adapter_controls'])==2
for test in native['adapter_controls']:
    assert f'test {test} ... FAILED' in (scratch/'skip-gv_windows_rotation.log').read_text()
assert any(f'test {test} ... FAILED' in (scratch/'skip-gv_windows_shader.log').read_text()
           for test in native['adapter_controls'])
if linked:
    path=root/'link-evidence.json'
    result=json.loads(path.read_text())
    result.update(exact3=os.environ['EXACT3_PIN'], native=native, commands=g.commands)
    assert native==old['extended']['native']
    path.write_text(json.dumps(result,indent=2)+'\n')
    sys.exit()
if g.mode=='record':
    shutil.copyfile(oracle/'vectors',root/vectors)
replay = g.replay(entries)
os.chdir(root)
portable = scratch/'portable.lsrk'
portable.write_bytes(faults.test_exports((scratch/'replay.lsrk').read_bytes()))
wasm_report=g.run([g.laser,'build',portable,'--target=wasm32','--release','--lean','-o',scratch/'portable.wasm'],'wasm')
count = int(g.run(['node','../oracle/wasm.cjs',scratch/'portable.wasm'],'node'))
assert count==replay['tests']
yes,sites=map(int,re.search(r'LEAN (\d+)/(\d+)',wasm_report).groups())
wasm=dict(tests=count,approved=yes,total=sites,residual=sites-yes)
integration=dict(rung=3,qualified=False,dependent='gpu-census requires Linux Vulkan')
if sys.platform=='darwin':
    stock=g.run(['cargo','test','--offline','--locked','--manifest-path',g.rust/'gpu/Cargo.toml',
                 '-p','exact-gpu-vulkan','--lib','--features',
                 'surface-tests,frame-pacing,borrowed-presentation,runtime-creation'],'stock')
    integration['stock_lib_tests']=int(re.search(r'running (\d+) tests?',stock)[1])
    integration['gate']='Vulkan crate cfg excludes Darwin'
if g.mode!='test':
    sweeps = campaigns(old.get('extended',{}).get('mutations',{}))
    baseline['extended'] = dict(lean=lean,native=native,replay=replay,wasm=wasm,integration=integration,
                                mutations=sweeps,commands=g.commands)
    save.write_text(json.dumps(baseline,indent=2)+'\n')
    print('Windows replay',replay,'Lean',lean,'Wasm',wasm)
