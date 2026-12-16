from pathlib import Path
import hashlib, json, os, platform, re, shlex, shutil, subprocess, sys, tempfile

import replay
mode=sys.argv[1] if len(sys.argv)>1 else 'check'
env=os.environ
laser=env['LASER']
rust=Path(env.get('RUST_TREE','')).resolve()
work=Path(env['CARGO_TARGET_DIR']).resolve()/'forma-watch'
work.mkdir(parents=True,exist_ok=True)
if mode=='replay':
    temp=tempfile.TemporaryDirectory(dir=work)
    work=Path(temp.name)
runs=[]
def call(args,rung=0):
    command=shlex.join(args).replace(laser,'$LASER')
    r=subprocess.run(args,cwd=work,text=True,capture_output=True)
    output=r.stdout+r.stderr
    if mode!='replay' or r.returncode:
        print(command,output[:900] if r.returncode else output[-1100:])
    row=dict(command=command,exit=r.returncode,rung=rung)
    lean=re.search(r'LEAN (\d+)/(\d+)',output)
    if lean: row.update(approved=int(lean[1]),residual=int(lean[2])-int(lean[1]))
    runs.append(row)
    count=re.search(r'compared (\d+) ',r.stderr)
    if count: row['random']=int(count[1])
    if r.returncode:
        (work/'last-failure.log').write_text(output)
    r.check_returncode()
    return r.stdout

def tests():
    guards=['walk','scrub','retention','fingerprint']
    for name in ['keybytes','symbols','session','ordering']:
        if Path(name+'.lsrk').exists():guards+=[name,name+'_extra']
    return '\n'.join([replay.names(),replay.checker(),replay.retention(),replay.observations()]+[
        Path('oracle',g+'.lsrk').read_text() for g in guards])

def original():
    source=(rust/'contract/cli/src/forma_walk.rs').read_text()
    (work/'row.rs').write_text(source[source.index('fn row_names('):].split('#[cfg(test)]')[0])
    values=re.findall(r'super::row_names\(("(?:[^"\\]|\\.)*")\)',source)
    assert len(values)==source.count('super::row_names(')>0
    values.extend(['""','"a.. a. .a 0z _ a- x.y(z)"', '"éz /one/ two \'q"','"AZaz09 Z-9. a1 (y)"'])
    (work/'inputs.rs').write_text('['+','.join(values)+']')
    shutil.copy('oracle/names.rs',work)
    call(['rustc','--edition=2021','-O','names.rs','-L','.','-l','static=watch'])
    if mode=='bench':
        samples=call(['./names','bench'])
        Path('oracle/bench.tsv').write_text(samples)
        return
    values=call(['./names'],2)
    runs[-1].update(vectors=len(values.splitlines()))
    assert Path('oracle/names.tsv').read_text()==values
    fold=source[source.index('    let fold = |name: &str|'):source.index('    let names: std::collections::HashSet')]
    classify=source[source.index('    let refs = |text: &str|'):source.index('    let mut key = String::new();',source.index('    let refs = |text: &str|'))]
    (work/'value.rs').write_text('fn original(input:&[&str],s:&str)->String {\n'+fold+
        'let names:std::collections::HashSet<_>=input.iter().map(|s|fold(s)).collect();\n'+classify+'value(s)\n}\n')
    shutil.copy('oracle/adapter/retention.rs',work/'adapter.rs')
    shutil.copy('oracle/retention.rs',work)
    shutil.copy('oracle/adapter/pool.rs',work)
    call(['rustc','--edition=2021','-O','retention.rs','-L','.','-l','static=watch'])
    observed=call(['./retention'],2)
    runs[-1].update(vectors=len(observed.splitlines()))
    assert Path('oracle/retention.tsv').read_text()==observed
    import controls, integration
    entries=controls.build(work,integration.binding_source())
    call(['rustc','--edition=2021','-O','controls.rs','-L','.','-l','static=watch'])
    refused=call(['./controls']).splitlines()
    assert sorted(refused)==[n+' rejected skip and substitution' for n in entries]
    runs[-1].update(entries=entries,observed=len(refused),absent_rejected=len(refused),substitution_rejected=len(refused))
    import observations
    observations.stage(rust/'contract/cli/src',work)
    call(['rustc','--edition=2021','-O','observations.rs'])
    observed=call(['./observations'],2)
    assert Path('oracle/observations.tsv').read_text()==observed
    runs[-1].update(walk=observed.count('walk\t'),slot=observed.count('slot\t'))
    check=(rust/'contract/cli/src/forma_check.rs').read_text()
    (work/'fingerprint_body.rs').write_text(check[check.index('pub(super) fn fingerprint_read('):check.index('/// Run `job`')])
    shutil.copy('oracle/adapter/fingerprint.rs',work/'fingerprint_adapter.rs')
    shutil.copy('oracle/fingerprint.rs',work)
    call(['rustc','--edition=2021','-O','fingerprint.rs','-L','.','-l','static=watch'])
    snapshots=call(['./fingerprint'],2)
    runs[-1].update(snapshots=int(snapshots.split()[0]),stamps=int(snapshots.splitlines()[1].split()[0]))
    body=check[check.index('use std::collections'):check.index('/// What the background build reads')]
    body+=check[check.index('impl Checker {'):check.index('#[cfg(test)]\nmod tests')]
    (work/'checker_body.rs').write_text(body)
    shutil.copy('oracle/checker.rs',work)
    call(['rustc','--edition=2021','-O','checker.rs'])
    events=call(['./checker'],2)
    runs[-1].update(events=len(events.splitlines()))
    assert Path('oracle/checker.tsv').read_text()==events
    import probes
    probes.stage(work)
    for file in ('ordering.rs','order_adapter.rs'):shutil.copy(Path('oracle')/file,work)
    for name,count in [('keybytes',1114112),('symbols',1000000),('session',1000000),('ordering',1000000)]:
        call(['rustc','--edition=2021','-O','--cfg','test',name+'.rs','-L','.','-l','static=watch'])
        call(['./'+name,str(count)],2)
        assert runs[-1]['random']>=1000000

for p in Path('vendor/base').glob('*.lsrk'):
    if mode!='replay':
        newest=sorted(Path('../../../base/snapshot').glob('[0-9]*'))[-1]
        assert p.read_bytes()==(newest/p.name).read_bytes()
        print(p.name,newest.name)
    shutil.copy(p,work)
shutil.copy(env.get("FW_SCHEMA","../shared/shared.lsrk"),work/"shared.lsrk")
shutil.copy('watch_fields.lsrk',work)
debug=Path('vendor/style/debug_data.lsrk')
assert debug.read_bytes()==Path('../../../kernel/style/debug_data.lsrk').read_bytes()
source='\n'.join(Path(p).read_text() for p in Path('sources.txt').read_text().splitlines())
source=debug.read_text()+'\n'+source
source='\n'.join(sorted(source.splitlines(),key=lambda line:not line.startswith('from ')))+'\n'
if mode!='replay':
    import edit
    source+=edit.k_source()
(work/'watch.lsrk').write_text(source)
if mode!='replay':
    pin=re.search(r'git=(\w+)',call([laser,'--version']))[1]
    assert pin==env['K_PIN']
    evidence=dict(compiler=pin,exact3=env['EXACT3_PIN'],host=platform.platform(),runs=runs,
                  rustc=call(['rustc','--version']).strip(),sha256=hashlib.sha256(source.encode()).hexdigest())
    call([laser,'build','watch.lsrk','--lean','--release','--static-lib','libwatch.a','--emit-abi','abi'],1)
    if mode!='--k-only': original()
    if mode=='bench': sys.exit()
test=tests()
(work/'tests.lsrk').write_text(source+'\n'+test)
result=json.loads(call([laser,'test','tests.lsrk','--json','--native-timeout-ms','3600000'],2))
names=re.findall(r'^pub fn (test_cli_\w+)\(\)',test,re.M)
assert result['ok'] and result['passed']==len(names)
assert [(e['path'],e['status']) for e in result['entries']]==[('tests.lsrk','complete')]
assert set(result['arms'])=={'native-o3','native-asan-ubsan','pilot'}
runs[-1].update(passed=len(names),arms=['O3','ASan/UBSan','Pilot'])
if mode=='replay': sys.exit()
driver='\n@export_abi\npub fn cli_fw_run() -> u32:\n'
driver+=''.join(f'\tif not {n}(): return {i+1}\n' for i,n in enumerate(names))
(work/'wasm.lsrk').write_text(source+'\n'+test+driver+'\treturn 0\n')
call([laser,'build','wasm.lsrk','--target=wasm32','--lean','--release','--wasm-export','laser_cli_fw_run','-o','tests.wasm'],1)
shutil.copy('oracle/wasm.js',work)
call(['node','wasm.js'],2)
runs[-1].update(passed=len(names))
if mode=='--k-only': sys.exit()
evidence['tests_sha256']=hashlib.sha256(test.encode()).hexdigest()
evidence['base_snapshot']=newest.name
evidence['source_files']=Path('sources.txt').read_text().splitlines()
evidence['oracle_source_hashes']={p.name:hashlib.sha256(p.read_bytes()).hexdigest()
    for p in sorted((rust/'contract/cli/src').glob('forma_*.rs')) if p.stem in ('forma_check','forma_walk','forma_scrub')}
(work/'core.json').write_text(json.dumps(evidence,indent=2)+'\n')
if mode=='core': sys.exit()
import sweep, integration, report, csv, new_sweep, capture, ordering

def equivalents(group):
    keys=('file','line','was','became','source')
    key=lambda r: tuple(r[k] for k in keys)
    ledger=Path('mutation-survivors.tsv')
    reasons={key(r):r['reason'] for r in csv.DictReader(ledger.open(),delimiter='\t') if r['file']==group} if ledger.exists() else {}
    raw=Path('oracle/sweeps')/Path(group).with_suffix('.tsv')
    survivors=[r for r in csv.DictReader(raw.open(),delimiter='\t') if r['result']=='SURVIVED']
    return [dict(r,reason=reasons[key(r)]) for r in survivors if reasons.get(key(r))]

errors=[]
try:
    if mode!='collect':
        integration.run_side('stock')
        integration.run_side('adapted')
        integration.trace()
        capture.run()
    evidence['integration']=report.record()
    if evidence['integration']['added_failures']: errors.append('new suite failures')
except Exception as e:
    errors.append(repr(e))
try:
    evidence['mutations']=[]
    evidence['sweep_invocation']=['python3 -Bu oracle/sweep.py names checker retention walk fingerprint scrub',
                                  'python3 -Bu oracle/new_sweep.py keybytes symbols session', 'python3 -Bu oracle/ordering.py']
    for group in evidence['source_files']:
        module=Path(group).stem
        result=(new_sweep if module in new_sweep.groups else sweep).sweep(module)
        evidence['mutations'].append(result)
        result['equivalent']=equivalents(group)
        # kmutate records any nonzero laser exit as refused. Do not give
        # an assertion credit to a run that reached the native time limit.
        table=Path('oracle/sweeps')/Path(group).with_suffix('.tsv')
        rows=list(csv.DictReader(table.open(),delimiter='\t'))
        result['possible_native_timeouts']=[r for r in rows if r['result']=='refused' and float(r['seconds'])>=300]
        result['refused_below_timeout']=result['refused']-len(result['possible_native_timeouts'])
        if result['refused']+len(result['equivalent'])!=result['seeded']:
            errors.append('surviving mutations in '+group)
except Exception as e:
    errors.append(repr(e))
evidence['errors']=errors
evidence['mode']=mode
evidence['rung3']=False
evidence['earlier_runs']='oracle/initial-evidence.json'
Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
if errors: raise SystemExit(errors)
