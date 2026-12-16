"""Rebuild in an isolated copy. No generated code goes in the reference tree."""
import csv, ctypes, hashlib, json, os, platform, re, shlex, shutil, subprocess, sys
from pathlib import Path

root = Path.cwd()
laser = os.environ['LASER']
target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
from audit import audit
# Check the actual published snapshots, including transitive imports.
refresh = root.parents[1]/'base/refresh.py'
fresh = subprocess.check_output([sys.executable,'-B',refresh,'vendor/base'],text=True)
print(fresh.replace(str(root)+'/',''),end='',flush=True)

def joined(paths):
    parts=[]
    for p in paths:
        src=re.sub(r'(?m)^from .* import .*','',p.read_text())
        parts.append(re.sub(r'(?m)^pub record ', 'record ',src))
    return '\n'.join(parts)

if sys.argv[1:] not in ([], ['bench'], ['k-only']):
    sys.exit('usage: ./check.sh [bench|k-only]')
bench = sys.argv[1:] == ['bench']
k_only = sys.argv[1:] == ['k-only']
work = target.parent / ('door-k-only' if k_only else 'door-check')
work.mkdir(parents=True,exist_ok=True)
report = dict(base_snapshot=fresh.split(' files match ')[1].split(',')[0],
              base_sha256={p.name:hashlib.sha256(p.read_bytes()).hexdigest()
                           for p in sorted(Path('vendor/base').glob('*.lsrk'))})
stage = report['rung1'] = dict(commands=[])
if not k_only:
    rust = Path(os.environ['RUST_TREE']).resolve()
    version = subprocess.check_output(['rustc','--version'],text=True).strip()
    assert version.split()[1]==re.search(r'channel\s*=\s*"([^"]+)"',(rust/'rust-toolchain.toml').read_text())[1],version
    compiler_pin = os.environ.get('K_PIN') or os.environ['LASER_PIN']
    rust_pin = os.environ['EXACT3_PIN']
    assert all(re.fullmatch('[a-f0-9]{40}',pin) for pin in (compiler_pin,rust_pin))
    report.update(rust_pin=rust_pin, compiler_pin=compiler_pin, rustc=version,
                  provenance=['$EXACT3_PIN','$K_PIN or $LASER_PIN','rustc --version'],
                  compiler_sha256=hashlib.sha256(Path(laser).read_bytes()).hexdigest(),
                  host=platform.platform())
    if not bench:
        (work/'evidence.json').unlink(missing_ok=True)
    with Path('coverage.csv').open() as f:
        rows=list(csv.DictReader(f))
    lines={str(p.relative_to(rust)):p.read_bytes().count(b'\n')
           for p in (rust/'modules/door/src').rglob('*.rs')}
    assert len(rows)==len(lines) and {r['rust_path']:int(r['rust_lines']) for r in rows}==lines
    assert all(r['status']=='replayed' for r in rows if r['kind']=='test')
    report['rust_lines']=dict(sorted(lines.items()))
    tree = work / 'exact'
    # Workspaces live under the supplied Cargo output, never in the reference.
    if tree.exists():
        shutil.rmtree(tree)
    shutil.copytree(rust, tree, symlinks=True, ignore=shutil.ignore_patterns('.git','target'))
    (tree/'modules/door/src/lib.rs').touch()
    crate = tree / 'modules/door'
    examples = crate / 'examples'
    examples.mkdir(exist_ok=True)

def compare(name, data):
    (work/name).write_text(data)
    if (root/'oracle'/name).read_bytes()!=data.encode():
        raise ValueError(f'{name} differs from the committed fixture. Inspect {work/name}')

def run(*args, cwd=work, mutation=False, hits=None):
    cmd = shlex.join(map(str,args)).replace(laser,'$LASER').replace(str(root),'$DOOR').replace(str(work),'$WORK').replace(str(target),'$CARGO_TARGET_DIR')
    stage['commands'].append(cmd)
    p = subprocess.run(args,cwd=cwd,text=True,capture_output=True)
    if mutation and p.returncode and '"failed"' in p.stdout:
        v = json.loads(p.stdout)
        if p.returncode==1 and not v['ok'] and v['failed'] > 0:
            return v
    if p.returncode or mutation:
        raise RuntimeError(cmd+'\n'+p.stderr[-4000:]+p.stdout[:1300])
    if hits is not None:
        hits.update(re.findall(r'@door-hit (\w+\.\w+)',p.stderr))
    return p.stdout

def check_batch(report, names, outcome):
    # A rejected entry or exhausted Pilot is not evidence that a
    # particular case passed or that its seeded mutation was caught.
    assert report['entry_errors']==report['fuel_exhausted']==0
    entry,=report['entries']
    assert entry['status']=='complete'
    cases=entry['tests']
    assert len(cases)==len(names)>0
    assert {case['name'] for case in cases}==names
    assert all(case['status']==outcome for case in cases)


def cargo(verb,*args,hits=None):
    return run('cargo',verb,'--offline','--locked','-p','exact-module-door',*args,cwd=tree,hits=hits)

body = Path('lib.lsrk').read_text()
lib = work / 'origin.lsrk'
lib.write_text(body)
if not k_only:
    shutil.copyfile('oracle/origins.rs',examples/'origins.rs')
run(laser,'build',lib,'--lean','--release','--emit-abi',work,'--static-lib',work/'liborigin.a')
if bench:
    (examples/'baseline.rs').write_text('#[path="'+str(work/'origin.rs')+'"] mod native;\n'+Path('oracle/bench.rs').read_text())
    cargo('rustc','--release','--example','baseline','--','-Lnative='+str(work),'-lstatic=origin')
    # A direct wait4 from Python includes the interpreter's pre-exec
    # footprint on Linux. Have the small external timer launch the child.
    def sample(arm):
        timer = ['time','-l'] if sys.platform=='darwin' else ['time','-f','%M']
        p = subprocess.run([*timer,target/'release/examples/baseline',arm],
                           capture_output=True,text=True,check=True,
                           env={**os.environ,'LC_ALL':'C'})
        if sys.platform=='darwin':
            rss = int(re.search(r'(\d+)\s+maximum resident set size',p.stderr)[1])
            return [int(p.stdout),(rss+1023)//1024]
        return [int(p.stdout),int(p.stderr)]
    for arm in ['rust','k']:
        sample(arm)
    pairs = [{a:sample(a) for a in (['rust','k'] if i%2 else ['k','rust'])} for i in range(7)]
    data = dict(workload='interactive auth, five origins x 1M',units=['ns','process peak KiB'],pairs=pairs)
    print(json.dumps(data))
    (work/'baseline.json').write_text(json.dumps(data,indent=2)+'\n')
    sys.exit()

proof = json.loads(run(laser,'verify',lib,'--lean','--json'))
assert proof['ok'] and proof['lean_certify_ok']
stage.update(approved=proof['lean_approved_sites'],residual=proof['lean_total_sites']-proof['lean_approved_sites'])
run(laser,'build',lib,'--lean','--release','--target=wasm32','-o','origin.wasm')
core = joined(Path(f'{name}.lsrk') for name in Path('order').read_text().split())
store = work / 'store.lsrk'
# The native owner imports data declarations. The replay and mutation
# tests inline those same declarations alongside private helpers.
fields = Path('door_fields.lsrk')
shutil.copyfile(fields,work/fields)
entry = 'from "door_fields.lsrk" import DoorTrace\n'+core
store.write_text(entry)
run(laser,'build',store,'--release','--lean','--owner','DoorStore','--emit-abi',work,'--static-lib',work/'libstore.a')
proof = json.loads(run(laser,'verify',store,'--lean','--json'))
assert proof['ok'] and proof['lean_certify_ok']
stage['store'] = dict(approved=proof['lean_approved_sites'],residual=proof['lean_total_sites']-proof['lean_approved_sites'])
schema_root=Path('vendor/modules/schema')
paths=[Path(p) if p.startswith('vendor/') else schema_root/p for p in (schema_root/'order').read_text().split()]
dependency=work/'dependency.lsrk'
dependency.write_text(joined(paths).expandtabs(2)+'\n'+Path('schema_bridge.lsrk').read_text().expandtabs(2))
run(laser,'build',dependency,'--symbol-prefix','doorms','--lean','--release','--emit-abi',work,'--static-lib',work/'libdependency.a')
proof = json.loads(run(laser,'verify',dependency,'--lean','--json'))
assert proof['ok'] and proof['lean_certify_ok']
stage['schema'] = dict(approved=proof['lean_approved_sites'],residual=proof['lean_total_sites']-proof['lean_approved_sites'])
stage['audit'] = dict(owner=audit(core),schema=audit(dependency.read_text()))
stage['store']['sha256']=hashlib.sha256(entry.encode()).hexdigest()
stage['store']['fields_sha256']=hashlib.sha256(fields.read_bytes()).hexdigest()
stage['schema']['sha256']=hashlib.sha256(dependency.read_bytes()).hexdigest()
import native_checks
for unit in ('store','dependency'):
    run('clang','-dynamiclib' if sys.platform=='darwin' else '-shared','-fPIC','-O0','-ffp-contract=off',unit+'.c','-o',unit+'.so')
    module=ctypes.CDLL(str(work/(unit+'.so')))
    if unit=='store':
        native_checks.owner(module,(work/'store.c').read_text())
    else:
        native_checks.bridge(module,'doorms')
    stage[unit if unit=='store' else 'schema']['abi_checks']=True
stage = report['rung2'] = dict(commands=[])
if k_only:
    raw = Path('oracle/vectors.txt').read_text()
else:
    run('rustc','--edition=2021','-O',root/'oracle/unicode.rs','-o',work/'unicode')
    table=run(work/'unicode')
    assert table==(schema_root/'unicode.lsrk').read_text(), 'Debug ranges disagree with pinned Rust'
    report['rung1']['unicode_table_sha256']=hashlib.sha256(table.encode()).hexdigest()
    shutil.copyfile('oracle/vectors.rs',examples/'vectors.rs')
    shutil.copyfile('oracle/lease.rs',examples/'lease.rs')
    fixture = (crate/'src/tests.rs').read_text()
    (examples/'fixture.inc').write_text(fixture[fixture.index('fn all_targets'):fixture.index('fn make_door')])
    shutil.copyfile('oracle/calls.rs',examples/'calls.rs')
    shutil.copyfile('oracle/extra.rs',examples/'extra.rs')
    shutil.copyfile('oracle/ownership.rs',examples/'ownership.rs')
    shutil.copytree(examples,work/'inputs',dirs_exist_ok=True)
    baseline=cargo('test','-p','exact-module-doubles','--lib')
    def suite_counts(log):
        return [(int(n),int(ignored)) for n,ignored in re.findall(
            r'test result: ok. (\d+) passed; 0 failed; (\d+) ignored',log)]
    def passed_tests(log):
        return sorted(re.findall(r'^test (.+?) \.\.\. ok$',log,re.M))
    reference=suite_counts(baseline)
    assert len(reference)==2 and all(n>0 and ignored==0 for n,ignored in reference),baseline
    reference_names=passed_tests(baseline)
    for index,package in enumerate(('door','doubles')):
        sources=(rust/'modules'/package/'src').rglob('*.rs')
        names=[m for f in sources for m in re.findall(r'#\[test\]\s+fn (\w+)',f.read_text())]
        assert len(names)==reference[index][0] and all(any(t.split('::')[-1]==n for t in reference_names) for n in names),names
    stage.update(reference_door=reference[0][0],reference_doubles=reference[1][0])
    generated=examples/'generated.rs'
    generated.write_text(f'#[allow(dead_code)] #[path="{root}/oracle/adapter/rows.rs"] mod rows;\n'+''.join(f'#[allow(dead_code)] #[path="{work}/{file}.rs"] mod {module};\n'
                                for file,module in [('store','native'),('dependency','dependency')])
                         +Path('oracle/generated.rs').read_text())
    cargo('rustc','--release','--example','generated','--','-Lnative='+str(work),'-lstatic=store','-lstatic=dependency')
    counts=list(map(int,run(target/'release/examples/generated').split()))
    assert len(counts)==6 and min(counts)>=1_000_000 and counts[4]==counts[5]==0x110000-0x800,counts
    stage['generated']=dict(zip(('support_tables','paths','urls','invalid_utf8','debug_scalars','case_scalars'),counts))
    print('generated',stage['generated'],flush=True)
    generated.unlink()
    import scaling
    rust_scale = scaling.measure(crate,cargo,False)
    raw = cargo('run','-q','--example','vectors')
    compare('vectors.txt',raw)
    probe = ('run','-q','--example','ownership','--','--predicate-probe')
    predicate_reference = cargo(*probe)
    public = cargo('run','-q','--example','ownership')
    assert public and 'float ' in public
    (work/'ownership.txt').write_text(public)
from testdata import vectors
tests,cases = vectors(raw)
portable = core.split('record DoorRow:')[0]+'\n'+Path('lib.lsrk').read_text()
wasm = work/'portable.lsrk'
wasm.write_text(portable+'\n'+'\n'.join(tests.values()))
stage['audit']=audit(wasm.read_text())
run(laser,'build',wasm,'--release','--lean','--target=wasm32','-o','portable.wasm')
stage['wasm_passed'] = int(run('node',root/'oracle/wasm.js','portable.wasm'))
assert stage['wasm_passed']==len(tests)
for name,data in cases.items():
    literal = ''.join(f'\\x{x:02x}' for x in data)
    tests[name] = f'pub fn test_{name}() -> u32:\n\tfacets no_gc, fuel\n\treturn door_replay(b"{literal}")\n'
private = sorted(Path('oracle/private').glob('*.lsrk'))
for p in private:
    tests['private_'+p.stem]=p.read_text()
stage.update(private_tests=len(private),traces=len(cases),
             command_steps=sum(line[0].isdigit() for line in raw.splitlines()))
body = joined([fields])+'\n'+core+'\n'+Path('oracle/replay.lsrk').read_text()
test = work / 'replay.lsrk'
test.write_text(body+'\n'+'\n'.join(tests.values()))
v = json.loads(run(laser,'test',test,'--json'))
assert v['ok'] and v['passed']==len(tests)>0
assert set(v['arms'])=={'native-o3','native-asan-ubsan','pilot'}
check_batch(v,set(re.findall(r'(?m)^(?:pub )?fn (test_\w+)\(',test.read_text())),'passed')
stage.update(arms=v['arms'],passed=v['passed'],refused={},test_report_version=v['test_report_version'])
stage['observations'] = sum(not line.startswith(('case ','observe ')) for line in raw.splitlines())
print('replayed',v['passed'],'cases',flush=True)
# Wasm uses the same state transitions. Export each u32 mismatch index
# as a boolean so the host can use the same ABI for every test.
program = joined([fields])+'\n'+core.split('owner DoorStore:')[0]+'\n'+Path('oracle/replay.lsrk').read_text()
for name,source in tests.items():
    if name in cases:
        source = '@export_abi\n'+source.strip().replace('-> u32:', '-> bool:')+'==0\n'
    program += '\n'+source
(work/'stateful.lsrk').write_text(program)
run(laser,'build','stateful.lsrk','--release','--lean','--target=wasm32','-o','stateful.wasm')
stage['wasm_replay_passed'] = int(run('node',root/'oracle/wasm.js','stateful.wasm'))
assert stage['wasm_replay_passed']==len(tests)
if k_only:
    print('K-only build, Lean, native ABI and replay passed,',stage['wasm_replay_passed'],'Wasm tests passed')
    sys.exit()
from directed import family
keys,before,after=family(body,tests)
for filename,program,mutated in [('seeds',before,False),('faults',after,True)]:
    group=work/(filename+'.lsrk')
    group.write_text(program)
    result=run(laser,'test',group,'--json',mutation=mutated)
    batch=result if mutated else json.loads(result)
    assert batch['arms']==v['arms'] and batch['ok']!=mutated
    outcome='failed' if mutated else 'passed'
    assert batch[outcome]==len(keys)
    check_batch(batch,{f'test_seed_{i}' for i in range(len(keys))},outcome)
stage['mutation_controls']=len(keys)
stage['refused']=dict.fromkeys(keys,1)
print(v['passed'],'tests,',len(stage['refused']),'mutations refused',flush=True)
stage = report['rung3'] = dict(commands=[])
import integrate
# Negative control for the integrated path. Invert the live-session
# check, then require test failures in both packages with that library.
bad = work/'negative'
bad.mkdir(exist_ok=True)
gate = 'if s.e!=0: return 10'
assert core.count(gate)==1
shutil.copyfile(fields,bad/fields)
(bad/'store.lsrk').write_text(entry.replace(gate,'if s.e==0: return 10'))
run(laser,'build',bad/'store.lsrk','--release','--lean','--owner','DoorStore','--emit-abi',bad,'--static-lib',work/'libfault.a')
compare('skip.json',integrate.install(work,rust,crate,root))
build=crate/'build.rs'
positive=build.read_text()
shutil.copyfile(bad/'store.rs',crate/'src/native.rs')
build.write_text(positive.replace('static=store','static=fault'))
negative=['cargo','test','--offline','--locked','--lib','--no-fail-fast','-p','exact-module-door','-p','exact-module-doubles']
stage['commands'].append(shlex.join(negative))
control=subprocess.run(negative,cwd=tree,text=True,capture_output=True)
failed=re.findall(r'^test (.+?) \.\.\. FAILED$',control.stdout,re.M)
assert control.returncode and any('typed_buffer' in name for name in failed) and any('l1_durable' in name for name in failed),control.stdout+control.stderr
stage['inverted_live_session_failures']=sorted(failed)
print('negative control',len(failed),'tests rejected the inverted session gate',flush=True)
shutil.copyfile(work/'store.rs',crate/'src/native.rs')
build.write_text(positive)
log=cargo('test','-p','exact-module-doubles')
results=suite_counts(log)
assert results[:2]==reference and passed_tests(log)==reference_names,log
stage.update(door=results[0][0],doubles=results[1][0],ignored=sum(i for _,i in results),passed=passed_tests(log))
stage['skipped_dispatch']=json.loads((work/'skip.json').read_text())
shutil.copytree(work/'inputs',examples)
overlay = cargo('run','-q','--example','vectors')
if overlay!=raw:
    import difflib
    raise RuntimeError(''.join(difflib.unified_diff(raw.splitlines(True),overlay.splitlines(True)))[:3000])
assert cargo(*probe)==predicate_reference
borrowed = cargo('run','-q','--example','ownership')
if public!=borrowed:
    import difflib
    raise RuntimeError(''.join(difflib.unified_diff(public.splitlines(True),borrowed.splitlines(True)))[:3000])
stage['ownership_lines']=len(public.splitlines())
stage['ownership_sha256']=hashlib.sha256(public.encode()).hexdigest()
stage['matched_lines']=len(raw.splitlines())
stage['full_values']=sum(line.startswith('observe ') for line in raw.splitlines())
stage['vector_sha256']=hashlib.sha256(raw.encode()).hexdigest()
print('integration',results[:2],stage['matched_lines'],'matched lines',flush=True)
k_scale = scaling.measure(crate,cargo,True)
assert [r[:2] for r in rust_scale]==[r[:2] for r in k_scale]
stage['scaling'] = dict(columns=['pairs','trace_events','rows','loan_bytes','symbol_bytes','blob_bytes'],
                        results=[r[:2]+r[3:] for r in k_scale])
comparison = dict(columns=['pairs','trace_events','rust_ns','k_ns'],
                  results=[a[:3]+[b[2]] for a,b in zip(rust_scale,k_scale)])
(work/'scaling.json').write_text(json.dumps(comparison,indent=2)+'\n')
print('scaling',comparison,flush=True)
import visits
expected=visits.install(rust,crate/'src')
hits=set()
log=cargo('test','-p','exact-module-doubles','--lib','--','--nocapture',hits=hits)
assert suite_counts(log)==reference,log
assert cargo('run','-q','--example','vectors',hits=hits)==raw
assert cargo('run','-q','--example','ownership',hits=hits)==public
assert hits==expected, sorted(expected-hits)
stage['commands'].append('DOOR_FLIP_PREDICATE=<empty,0,1> $CARGO_TARGET_DIR/debug/examples/ownership --predicate-probe')
stage['predicate_controls']=visits.predicate_controls(predicate_reference,target,tree)
print('predicate controls',stage['predicate_controls'],flush=True)
pairs={'vectors':raw,'ownership':public}
stage['commands'].append('DOOR_SKIP=<each runtime method> $CARGO_TARGET_DIR/debug/examples/{vectors,ownership}')
refused=visits.controls(expected,target,pairs,tree)
assert refused.keys()==expected, sorted(expected-refused.keys())
stage['individual_skips']=refused
print(len(refused),'individual adapter bypasses detected',flush=True)
stage['runtime_methods']=sorted(hits)
print(len(hits),'public methods reached K at runtime',flush=True)
(work/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
print('Evidence written to',work/'evidence.json')
