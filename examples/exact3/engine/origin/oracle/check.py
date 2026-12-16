import hashlib, json, os, platform, re, subprocess, sys
from pathlib import Path

env = os.environ
work = Path(env['TMPDIR'])
laser = env['LASER']
from replay import generate
files = ['vendor/store/collection-api/vendor/base/text','vendor/store/collection-api/lib','vendor/store/collection-api/digest','types','lib','links','paged','catalog','door','served','hook','development','styled','rows','session','clock','opening','url']
src = '\n'.join(Path(f+'.lsrk').read_text() for f in files)
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
commands = []

def verify_base():
    snapshots=sorted(Path('../../base/snapshot').glob('[0-9][0-9][0-9]'))
    for file in sorted(Path('vendor').glob('**/base/**/*.lsrk')):
        matches=[v.name for v in snapshots if (v/file.name).is_file() and (v/file.name).read_bytes()==file.read_bytes()]
        assert matches and matches[-1]==snapshots[-1].name,(file,matches)
        print('base',file,matches[-1],file=sys.stderr)
verify_base()

def run(*args, cwd=work, bad=False, overrides=None):
    cmd = ' '.join(map(str,args)).replace(laser,'$LASER').replace(str(work),'$WORK').replace(str(Path.cwd()),'.').replace(str(Path(env['CARGO_TARGET_DIR'])),'$CARGO_TARGET_DIR')
    options = dict(env, CCC_OVERRIDE_OPTIONS='x-fuse-ld=lld') if args[:2]==(laser,'test') and sys.platform=='darwin' else env
    p = subprocess.run(args, env=dict(options, **(overrides or {})), cwd=cwd, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if args[0]=='rustc' and '-o' in args:
        cmd=re.sub(r'(-Ldependency=\S+ )+',r'[Cargo artifact search paths] ',cmd)
    invocation={'command':cmd,'exit':p.returncode}
    if cwd!=work: invocation['cwd']='$RUST_TREE' if cwd==tree else '$WORK/mirror'
    if args[:2]==(laser,'test') and sys.platform=='darwin': invocation['CCC_OVERRIDE_OPTIONS']='x-fuse-ld=lld'
    if overrides: invocation['environment']={k:v.replace(str(work),'$WORK') for k,v in overrides.items()}
    commands.append(invocation)
    if (p.returncode!=0)!=bad:
        print(cmd,p.stdout[-3000:])
        raise RuntimeError(cmd)
    return p.stdout

def rust(file, release=False, extra=()):
    args=['cargo','build','--offline','--locked','-p','exact-engine-origin','--message-format=json']
    if release: args.append('--release')
    log=run(*args,cwd=tree)
    artifacts=[json.loads(line) for line in log.splitlines() if line.startswith('{')]
    libs={r['target']['name']:p for r in artifacts if r['reason']=='compiler-artifact'
          for p in r['filenames'] if p.endswith('.rlib')}
    if file=='generated':
        env['EO_ABI']=str(work/'abi/origin.rs')
        extra=('-O','-L','native=.','-lstatic=origin','--extern','exact_collection_api='+libs['exact_collection_api'],'--extern','exact_core_fetch='+libs['exact_core_fetch'])
    run('rustc','--edition=2021',Path('oracle',file+'.rs').resolve(),'-o',file,
        *['-Ldependency='+p for p in sorted({str(Path(f).parent) for r in artifacts if r['reason']=='compiler-artifact' for f in r['filenames']})],
        '--extern','exact_engine_origin='+libs['exact_engine_origin'],*extra)
    return run(work/file,cwd=tree)

from vectors import cases, catalog_edges

def replay(source,tests,bad=False):
    (work/'cases.lsrk').write_text(source+tests)
    report=json.loads(run(laser,'test','cases.lsrk','--json','--native-timeout-ms','3600000',bad=bad))
    assert report['test_report_version']==2 and report['entry_errors']==report['fuel_exhausted']==0
    entry,=report['entries']
    assert entry['path']=='cases.lsrk' and entry['status']=='complete' and not entry['error'],entry
    results=entry['tests']
    wanted=re.findall(r'^(?:pub )?fn (test_\w+)\(',source+tests,re.M)
    assert wanted and sorted(wanted)==sorted(t['name'] for t in results)
    failed=[t['name'] for t in results if t['status']=='failed']
    assert report['failed']==len(failed) and report['ok']==(not bad)
    assert report['passed']==sum(t['status']=='passed' for t in results)==len(results)-len(failed)
    if bad:
        assert any(name.startswith('test_eo_') for name in failed),report['failures']
        return
    assert not failed
    return len(results)

def library():
    (work/'origin.lsrk').write_text(src)
    log=run(laser,'build','origin.lsrk','--release','--lean','--emit-abi','abi','--static-lib','liborigin.a')
    ok,n,left=map(int,re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean, (\d+) residual',log).groups())
    assert ok+left==n
    return dict(approved=ok,sites=n,residual=left,sha256=hashlib.sha256(src.encode()).hexdigest())

vectors=Path('oracle/vectors.txt')
trace=Path('oracle/observed.txt').read_text()
private='\n'.join(p.read_text() for p in sorted(Path('oracle/private').glob('*.lsrk')))+catalog_edges()
def wasm_tests(want):
    log=run(laser,'build','cases.lsrk','--target=wasm32','--release','--lean','-o','cases.wasm')
    approved,n=map(int,re.search(r'LEAN (\d+)/(\d+)',log).groups())
    count=int(run('node',Path('oracle/wasm.js').resolve(),'cases.wasm'))
    assert count==want
    return dict(approved=approved,sites=n,residual=n-approved,tests=count)
def plan_checks(mutate=True):
    import refusals
    data=json.loads(Path('oracle/plan-inputs.json').read_text())
    unit=refusals.program(data)
    passed=replay(unit,'')
    assert passed==len(data)
    result=dict(tests=passed,sha256=hashlib.sha256(unit.encode()).hexdigest(),wasm=wasm_tests(passed))
    changes=[('r.error=plan_error(tag: PLAN_BAD_MAGIC','r.error=plan_error(tag: PLAN_INVALID'),
             ('r.pos!=site.statement_offset or r.pos<end','r.pos!=site.statement_offset'),
             ('if (as_u32(hit)&1073741824)!=0: return PLAN_REFUSE_ARGUMENT','if false: return PLAN_REFUSE_ARGUMENT')]
    if mutate:
        for original,wrong in changes:
            assert unit.count(original)==1
            replay(unit.replace(original,wrong),'',True)
        result['mutations']=changes
    print('Plan refusals',result)
    return result

if mode=='check':
    import audit
    audit.audit(work/'mutations',verify_only=True)
if mode=='plan':
    plan_checks()
    sys.exit()
if mode=='mutate':
    import audit
    audit.audit(work/'mutations')
    sys.exit()
if mode=='replay':
    print('library',library())
    passed=replay(src,cases(vectors.read_text())+generate(trace)+private)
    print(passed,wasm_tests(passed))
    plan_checks(False)
    sys.exit()
from mutations import mutations
from fault import program
def seeds():
    for original,wrong in mutations:
        module,=[f for f in files if original in Path(f+'.lsrk').read_text()]
        portion,checks=program(module)
        assert portion.count(original)==1,original
        replay(portion.replace(original,wrong),checks,True)
        print('refused',module,original)
if mode=='seeds':
    seeds()
    sys.exit()
tree=Path(env['RUST_TREE'])
rustc=run('rustc','--version').strip()
assert rustc.startswith('rustc 1.100.1 ')
lean=library()
def generated():
    seed,count,invalid,row_errors,schemas=map(int,rust('generated').split())
    assert count>=1_000_000 and 0<invalid<count and 0<row_errors<count
    entries=sorted(set(re.findall(r'k::(eo_\w+)\(',Path('oracle/generated.rs').read_text().split('fn main() {')[1])))
    # Every exported input byte slice must participate in this comparison.
    readers={name for name,args in re.findall(r'^pub fn (eo_\w+)\(([^)]*)\)',src,re.M)
             if re.search(r'(?<!edit )\b\w+: Slice\[u8\]',args)}
    assert readers<=set(entries),readers-set(entries)
    return dict(seed=seed,per_entry=count,invalid_utf8=invalid,row_refusals=row_errors,schemas=schemas,fresh_schemas=count,
                entries=entries)
if mode=='generate':
    print(generated())
    sys.exit()
if mode=='bench':
    original=(tree/'engine/origin/src/lib.rs').read_text()
    field=re.search(r'pub const fn field_number.*?\n}',original,re.S)[0]
    (work/'field.rs').write_text(field)
    env.update(EO_ABI=str(work/'abi/origin.rs'),EO_FIELD=str(work/'field.rs'))
    run('rustc','--edition=2021','-O',Path('oracle/bench.rs').resolve(),'-L','.', '-lstatic=origin','-o','bench')
    print(run(work/'bench'),end='')
    sys.exit()
if mode=='linked':
    import linked,shutil,suite,reach,confirm,skip
    deps=linked.build(run,work,laser)
    suite.observe.base()
    linked.install(tree,suite.observe.stage)
    main=work.parent
    for name in ['flat','mapped','paged','notebook','projected','reply-body']:
        shutil.copyfile(main/name,work/name)
    result=suite.integrate(run)
    observed=suite.endpoints(run,'integrated')
    assert observed==[line for line in (main/'observer-endpoints.log').read_text().splitlines() if line.startswith('ORACLE ')]
    fixtures=suite.fixtures(run)
    baseline=json.loads((main/'evidence.json').read_text())
    assert baseline['compiler']==env['LASER_PIN'] and baseline['rustc']==rustc and baseline['rung1']['sha256']==lean['sha256']
    assert fixtures==baseline['fixtures']
    ignored=suite.ignored(run)
    assert ignored==baseline['ignored']
    record=reach.report(work)
    ref=(main/'unmodified.log').read_text()
    comparison=confirm.verify(work,ref,record)
    skip.require(record,Path('oracle/reach.tsv').read_text(),ref+(work/'ignored.log').read_text()+(work/'integrated-endpoints.log').read_text())
    faults,changed,payload=skip.probe(work,record,suite.observe.stage)
    assert set(faults)==set(baseline['rung3']['skipped_call_failures'])
    assert payload==baseline['rung3']['catalog_probe']
    (work/'linked.json').write_text(json.dumps(dict(compiler=env['LASER_PIN'],rustc=rustc,
        exact3=env['EXACT3_PIN'],dependencies=deps,library=lean,cases=comparison,
        integrated=result,fixtures=fixtures,supplement=observed,ignored=ignored,skipped_call_failures=faults,wrong_results=changed,catalog_probe=payload,
        commands=commands),indent=2)+'\n')
    print('linked suite',result,len(faults))
    sys.exit()
if mode=='integrate':
    import suite
    print(suite.integrate(run),suite.endpoints(run,'integrated'),suite.ignored(run))
    sys.exit()
def overflow_checks():
    original=(tree/'engine/origin/src/lib.rs').read_text()
    (work/'field.rs').write_text(re.search(r'pub const fn field_number.*?\n}',original,re.S)[0])
    env.update(EO_ABI=str(work/'abi/origin.rs'),EO_FIELD=str(work/'field.rs'))
    settings={}
    for debug in ('yes','no'):
        for checks in ('yes','no'):
            run('rustc','--edition=2021','-Cdebug-assertions='+debug,'-Coverflow-checks='+checks,
                Path('oracle/overflow.rs').resolve(),'-L','.', '-lstatic=origin','-o','overflow')
            result=run(work/'overflow').strip()
            assert result==('panic' if checks=='yes' else 'wrap')
            settings[f'debug={debug},overflow={checks}']=result
    return settings
overflow=overflow_checks()
differential=generated()
data=rust('reference')
(work/'vectors.txt').write_text(data)
assert vectors.read_text()==data
import suite
reference=run('cargo','test','--offline','--locked','-p','exact-engine-origin','-p',
              'exact-engine-origin-development','--all-features','--','--test-threads=1',cwd=tree)
(work/'unmodified.log').write_text(reference)
ignored_control=suite.ignored(run,True)
control,events,expected=suite.harvest(run)
supplement=suite.endpoints(run,'observer')
native=suite.endpoints(run,'observer',native=True)
tests=cases(data)+generate(trace)+private
passed=replay(src,tests)
lean['wasm_tests']=wasm_tests(passed)
wasm=run(laser,'build','origin.lsrk','--target=wasm32','--release','--lean','-o','origin.wasm')
ok,n=map(int,re.search(r'LEAN (\d+)/(\d+)',wasm).groups())
lean['wasm']=dict(approved=ok,sites=n,residual=n-ok)
seeds()
plan_result=plan_checks()
integrated=suite.integrate(run)
extra=re.findall(r'^test probe::eo_.*? \.\.\. ok$',(work/'observer.log').read_text(),re.M)
assert extra and dict(integrated,origin=integrated["origin"]+len(extra))==control
assert supplement==suite.endpoints(run,'integrated')
assert native==suite.endpoints(run,'integrated',native=True)
assert expected==suite.fixtures(run)
ignored=suite.ignored(run)
assert ignored==ignored_control
import reach, confirm, skip, csv
reach_log=reach.report(work)
reach_path=Path('oracle/reach.tsv')
skip.require(reach_log,reach_path.read_text(),reference+(work/'ignored.log').read_text()+(work/'integrated-endpoints.log').read_text()+(work/'integrated-native-endpoints.log').read_text())
negative,changed,payload=skip.probe(work,reach_log,suite.observe.stage)
direct=set()
for path in [Path('oracle/adapter.py'),*Path('oracle/adapter').glob('*.rs'),*Path('oracle/adapter').glob('*.py')]:
    direct.update(re.findall(r'k::(eo_\w+)\(',path.read_text()))
assert direct==set(negative), (direct-set(negative),set(negative)-direct)
(work/'reach.tsv').write_text(reach_log)
with Path('coverage.csv').open() as f:
    rows=list(csv.DictReader(f))
assert len({r['rust_path'] for r in rows})==len(rows)
for r in rows:
    path=tree/r['rust_path']
    assert path.read_bytes().count(b'\n')==int(r['rust_lines']),path
    assert r['kind']!='test' or r['status']!='complete',path
    if r['kind']=='test':
        assert path.read_bytes()==(suite.observe.stage/r['rust_path']).read_bytes(),path
    for unit in r['k_paths'].split(): assert Path(unit).is_file(),unit
assert set(r['rust_path'] for r in rows)=={
    str(p.relative_to(tree)) for sub in ('src','tests')
    for p in (tree/'engine/origin'/sub).rglob('*.rs')}
finished=[r['rust_path'] for r in rows if r['rung']=='3' and r['status']=='complete']
comparison=confirm.verify(work,reference,reach_log)
evidence=dict(overflow=overflow,plan=plan_result,generated=differential,unmodified=comparison,successful_call_traces=len(reach_log.splitlines())-1,fixtures=expected,host=platform.platform(),rustc=rustc,compiler=env['LASER_PIN'],exact3=env['EXACT3_PIN'],
              rung1=lean,rung2=dict(vectors=len(data.splitlines()),events=events,unique=len(trace.splitlines()),observer=control,passed=passed,mutations=mutations),
              mixed_integration=integrated,ignored=ignored,rung3=dict(files=finished,supplement=supplement,native=native,skipped_call_failures=negative,wrong_results=changed,catalog_probe=payload),commands=commands)
if mode=='all':
    import audit
    audit.audit(work/'mutations')
(work/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
if mode!='refresh':
    saved=json.loads(Path('evidence.json').read_text())
    for key in ('compiler','exact3','rustc','generated','rung1','plan','overflow'):
        assert json.loads(json.dumps(evidence[key]))==saved[key],('evidence drift',key,saved[key],evidence[key])
    assert saved['rung3']['catalog_probe']==payload
    assert saved['rung2']['mutations']==json.loads(json.dumps(mutations))
print(lean,passed)
print('evidence',work/'evidence.json')
