"""Derive counts from this run. Never promote a failed or missing arm."""
import gzip
import hashlib
import json
import os
from pathlib import Path
import platform
import re


s=Path(os.environ['S'])
def log(file):
    return (s/file).read_text()
def first(pattern,file):
    return re.search(pattern, log(file))[1]
def tests(file):
    return sum(map(int,re.findall(r'test result: ok\. (\d+) passed',log(file))))
def arm(file,path=None):
    r=json.loads(log(file).splitlines()[0])
    assert r['ok'] and r['failed']==0 and r['arms']==['native-o3','native-asan-ubsan','pilot']
    assert r['test_report_version']==2 and r['entry_errors']==0
    entry,=r['entries']
    expected=Path(path) if path else s/Path(file).with_suffix('.lsrk')
    assert Path(entry['path']).resolve()==expected.resolve() and entry['status']=='complete'
    assert len(entry['tests'])==r['passed']>0 and all(t['status']=='passed' for t in entry['tests'])
    declared=re.findall(r'^(?:pub )?fn (test_\w+)\(',expected.read_text(),re.M)
    assert sorted(t['name'] for t in entry['tests'])==sorted(declared)
    return r['passed']
verified=json.loads(log('verify.json'))
assert verified['ok'] and verified['certify_ok'] and verified['verification_mode']=='lean4'
approved,total=map(int,re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean',log('build.log')).groups())
assert f'LEAN {approved}/{total}' in log('wasm.log')
groups=[arm(f'v{i}.log') for i in range(3)]
counts={k:len(log(k+'.cases').splitlines()) for k in ['turns','json','codec','audit']}
wasm=int(first(r'wasm matched (\d+)','wasm-run.log'))
assert sum(groups)==sum(counts.values())==wasm
mutants=int(first(r'MUTANTS_FOUND (\d+)','integrated.log'))
assert mutants==int(first(r'MUTANTS_FOUND (\d+)','tests.log'))==48
seeds=log('seed.log').count('refused ')
assert all(f'refused audit {c} ' in log('seed.log') for c in 'ABCDEFGHIJKL')
assert all(f'refused P{i} ' in log('seed.log') for i in [1,2,4,8])
assert seeds==41 and '"failed":1' in log('spend.log')
assert tests('tests.log')==tests('integrated.log')==58 and tests('dependent.log')==2
states,edges=map(int,re.search(r'matched (\d+) states (\d+) transitions',log('search.log')).groups())
assert f'GATE_STATES {states} TRANSITIONS {edges}' in log('integrated.log')
echo=arm('echo/results.log',s/'echo/testecho.lsrk')
assert echo==8 and f'wasm matched {echo} vectors' in log('echo.log')
caps=log('reference-cap.log').splitlines()
assert Path('oracle/carrier.txt').read_text().splitlines()==[line.split(' Observation ')[0] for line in caps[:11]]
fixed=json.loads(gzip.decompress(Path('oracle/vectors.json.gz').read_bytes()))
assert Path('oracle/audit.json').read_bytes()==(s/'audit.json').read_bytes()
assert fixed+json.loads(log('audit.json'))==json.loads(log('vectors.json'))
assert log('vectors.json')==log('control/vectors.json')
scalars,whitespace=map(int,re.search(r'matched (\d+) Unicode scalars, (\d+) whitespace',log('control.log')).groups())
assert whitespace==len(log('whitespace.txt').splitlines())
assert scalars==0x110000-0x800
assert len(caps)==52 and caps==log('integrated-cap.log').splitlines()
assert 'UnknownCapability' in caps[0]
assert verified['lean_certify_ok'] and approved==verified['lean_approved_sites'] and total==verified['lean_total_sites']
sessions,steps=map(int,re.search(r'incremental matched (\d+) sessions (\d+) steps',log('wasm-run.log')).groups())
assert sessions==sum(line.startswith('7 ') for line in log('turns.cases').splitlines())
assert log('start.json')==log('end.json')
assert 'laser_model_ledger(' in log('abi/model.h')
assert 'laser_model_session(' in log('abi/model.h')
assert f'wasm matched {wasm} vectors' in log('control.log')
protocol=log('reference-protocol.log').splitlines()
assert protocol and protocol==log('integrated-protocol.log').splitlines()
skipped=re.findall(r'^refused skip (\S+)$',log('skip.log'),re.M)
assert skipped and len(skipped)==len(set(skipped))
method_names=[line.split()[0] for line in log('reference-methods.log').splitlines()]
assert len(set(method_names))==len(method_names)>0
for kind in ['skip','replay']:
    seen=re.findall(r'^refused method '+kind+r' (\S+)$',log('skip.log'),re.M)
    assert sorted(seen)==sorted(method_names)
originals=re.findall(r'^refused original (.+)$',log('skip.log'),re.M)
assert originals==['AF1 Verdict::delivered','AF2 Fixture::from_id']
growth=list(map(int,log('growth.log').split()))
assert growth==[1<<23,1<<24]
typed=log('typed.log').count('refused ')
assert typed==4
generated={}
for line in log('generated.log').splitlines():
    label,mode,ok,bad,_,seed=line.split()
    assert label=='generated' and mode not in generated
    assert int(ok)>0 and int(bad)>0 and int(ok)+int(bad)>=1_000_000
    generated[mode]={'accepted':int(ok),'refused':int(bad),'seed':seed}
assert set(generated)==set(map(str,list(range(1,6))+list(range(12,22)))) | {'session2','session3'}
spend=json.loads(log('spend.log').splitlines()[0])
assert not spend['ok'] and spend['entry_errors']==0 and spend['failed']==1
assert [(e['path'],e['status']) for e in spend['entries']]==[(str(s/'spend.lsrk'),'complete')]
assert spend['entries'][0]['tests']==[{'name':'test_model_spent','status':'failed'}]
assert 'laser_model_fault_session(' in log('faultabi/faults.h')
assert 'laser_model_session(' not in log('faultabi/faults.h')+log('packabi/packed.h')
shared_tests=arm('shared/test.log',s/'shared/client.lsrk')
assert f'wasm matched {shared_tests} shared tests and 22 Rust verdicts' in log('shared/wasm-run.log')
shared_approved,shared_total=map(int,re.search(r'LEAN (\d+)/(\d+)',log('shared/native.log')).groups())
assert f'LEAN {shared_approved}/{shared_total}' in log('shared/wasm.log')
view_counts=list(map(int,re.findall(r'\d+',log('shared/native-run.log'))))
assert len(view_counts)==5 and all(view_counts)
header=log('shared/abi/model_protocol.h')
for name,size,fields in [('ModelCapabilityInfo',40,'ticket session generation owner kind recovery'),
                         ('ModelTurn',24,'session generation verdict')]:
    assert f'sizeof({name}) == {size}u' in header and f'_Alignof({name}) == 8u' in header
    for field,offset in zip(fields.split(),[0,8,16,24,32,36]):
        assert f'offsetof({name}, {field}) == {offset}u' in header
        assert ('uint32_t' if field in ('kind','recovery','verdict') else 'uint64_t')+' '+field+';' in header
shared=json.loads(Path('shared/sweeps.json').read_text())
assert shared['compiler_pin']==json.loads(log('start.json'))['compiler_pin']
for path,sha in shared['sha256'].items():
    assert hashlib.sha256(Path(path).read_bytes()).hexdigest()==sha, path
assert set(shared['samples'])=={str(p) for p in Path('shared').glob('*.lsrk')}
for sample in shared['samples'].values():
    assert sample['seeded']==sample['refused']+sample['equivalent']==40
shared.update(dict(zip(['sessions','views','issued','older_sessions','older_generations'],view_counts)))
shared.update(three_arm_tests=shared_tests,wasm_tests=shared_tests,wasm_verdicts=22,
              client_lean_approved=shared_approved,client_lean_residual=shared_total-shared_approved)
result={
 **json.loads(log('start.json')),
 'host':platform.platform(),
 'source_sha256':hashlib.sha256((s/'model.lsrk').read_bytes()).hexdigest(),
 'vectors_sha256':hashlib.sha256((s/'vectors.json').read_bytes()).hexdigest(),
 'entry':'bash check.sh',
 'rungs':{
  '1':{'commands':['python3 oracle/identity.py','bash oracle/join.sh','laser verify model.lsrk --lean --target=native64 --json',
                   'bash oracle/native.sh vectors codec loans search cap protocol adapter/growth adapter/methods','laser build model.lsrk --release --lean --target=wasm32 -o model.wasm'],
       'lean_approved':approved,'lean_residual':total-approved,'verified':verified['lean_certify_ok'],'verified_fns':verified['verified_fns'],'total_fns':verified['total_fns'],'targets':['native64','wasm32']},
  '2':{'commands':['python3 oracle/sweeps.py','bash oracle/shared.sh','rustc --edition=2024 -O oracle/whitespace.rs -o $S/whitespace','$S/whitespace','cmp oracle/whitespace.txt $S/whitespace.txt','bash oracle/reference.sh','python3 oracle/harvest.py','bash oracle/json.sh','bash oracle/generated.sh','TRIAL_DIR=$S/control bash oracle/fast.sh','TRIAL_DIR=$S/control bash oracle/fast.sh replay','python3 oracle/typed.py','laser test repro/closed.lsrk --json','bash oracle/slice.sh','bash oracle/echo.sh','vectors','codec','loans',
                   'python3 oracle/cases.py turns json codec audit','node oracle/wasm.js','laser test loans.lsrk --json',
                   'laser test v{0,1,2}.lsrk --json (separately)','search','python3 oracle/mutate.py','bash oracle/adapter/run.sh'],
       'reference_tests':tests('tests.log'),'prefixes':int(first(r'harvested (\d+)','harvest.log')),
       'three_arm_vectors':counts,'three_arm_groups':groups,'echo_app_vectors':echo,'shared':shared,'three_arm_total':shared_tests+echo+sum(groups)+arm('loantest.log',s/'loans.lsrk')+arm('slice.log',s/'verdict.lsrk')+arm('closed.log','repro/closed.lsrk'),
       'wasm_vectors':wasm+echo,'incremental_sessions':sessions,'incremental_steps':steps,'native_codec_cases':int(first(r'matched (\d+)','codec.log')),
       'mutation_samples':json.loads(log('sweeps.json')),
       'unicode_scalars':scalars,'unicode_whitespace':whitespace,
       'generated_inputs':generated,'native_verdicts':int(first(r'matched all (\d+)','slice.log')),'loan_checks':log('loans.log').strip(),
       'explorer':log('search.log').splitlines()[-1],'refused_mutations':{'wasm':seeds,'typed_wasm':typed,'verdict':1,'explorer':mutants}},
  '3':{'commands':['cap','protocol','adapter/growth','adapter/methods','diff -u reference-protocol.log integrated-protocol.log','python3 oracle/adapter/skip.py','bash oracle/adapter/run.sh','diff -u reference-cap.log integrated-cap.log',
          'cargo test --release --offline --locked -p exact-model -- --test-threads=1 --nocapture',
          'cargo test --release --offline --locked -p exact-explore'],
       'methods':method_names,'method_skips_refused':len(method_names),
       'method_replays_refused':len(seen),'original_bodies_refused':originals,'padded_session_loans':growth,
       'protocol_comparisons':len(protocol),'skipped_operations_refused':skipped,
       'carrier_comparisons':len(caps),'model_object_sha256':hashlib.sha256((s/'model.o').read_bytes()).hexdigest(),
       'model_tests':tests('integrated.log'),'exact_explore_tests':tests('dependent.log'),
       'states':states,'transitions':edges,'test_faults_found':mutants}
 }}
Path('evidence.json').write_text(json.dumps(result,indent=2)+'\n')
print('wrote evidence.json')
