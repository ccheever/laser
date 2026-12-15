"""Derive counts from this run. Never promote a failed or missing arm."""
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import subprocess

s=Path(os.environ['S'])
def log(file):
    return (s/file).read_text()
def first(pattern,file):
    return re.search(pattern, log(file))[1]
def tests(file):
    return sum(map(int,re.findall(r'test result: ok\. (\d+) passed',log(file))))
def arm(file):
    r=json.loads(log(file).splitlines()[0])
    assert r['ok'] and r['failed']==0 and r['arms']==['native-o3','native-asan-ubsan','pilot']
    return r['passed']
verified=json.loads(log('verify.json'))
assert verified['ok'] and verified['certify_ok'] and verified['verification_mode']=='lean4'
approved,total=map(int,re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean',log('build.log')).groups())
assert f'LEAN {approved}/{total}' in log('wasm.log')
groups=[arm(f'v{i}.log') for i in range(3)]
counts={k:len(log(k+'.cases').splitlines()) for k in ['turns','json','codec']}
wasm=int(first(r'wasm matched (\d+)','wasm-run.log'))
assert sum(groups)==sum(counts.values())==wasm
mutants=int(first(r'MUTANTS_FOUND (\d+)','integrated.log'))
assert mutants==int(first(r'MUTANTS_FOUND (\d+)','tests.log'))==48
seeds=log('seed.log').count('refused ')
assert seeds==18 and '"failed":1' in log('spend.log')
assert tests('tests.log')==tests('integrated.log')==58 and tests('dependent.log')==2
states,edges=map(int,re.search(r'matched (\d+) states (\d+) transitions',log('search.log')).groups())
assert f'GATE_STATES {states} TRANSITIONS {edges}' in log('integrated.log')
result={
 'rust_pin':'fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',
 'compiler_pin':os.environ['MODEL_PIN'],
 'host':platform.platform(),
 'source_sha256':hashlib.sha256((s/'model.lsrk').read_bytes()).hexdigest(),
 'vectors_sha256':hashlib.sha256((s/'vectors.json').read_bytes()).hexdigest(),
 'entry':'bash check.sh',
 'rungs':{
  '1':{'commands':['bash oracle/join.sh','laser verify model.lsrk --lean --target=native64 --json',
                   'bash oracle/native.sh vectors codec loans search','laser build model.lsrk --release --lean --target=wasm32 -o model.wasm'],
       'lean_approved':approved,'lean_residual':total-approved,'verified':True,'targets':['native64','wasm32']},
  '2':{'commands':['bash oracle/reference.sh','python3 oracle/harvest.py','bash oracle/json.sh','bash oracle/slice.sh','vectors','codec','loans',
                   'python3 oracle/cases.py turns json codec','node oracle/wasm.js','laser test loans.lsrk --json',
                   'laser test v{0,1,2}.lsrk --json (separately)','search','python3 oracle/mutate.py','bash oracle/adapter/run.sh'],
       'reference_tests':tests('tests.log'),'prefixes':int(first(r'harvested (\d+)','harvest.log')),
       'three_arm_vectors':counts,'three_arm_groups':groups,'three_arm_total':sum(groups)+arm('loantest.log')+arm('slice.log'),
       'wasm_vectors':wasm,'native_codec_cases':int(first(r'matched (\d+)','codec.log')),
       'native_verdicts':int(first(r'matched all (\d+)','slice.log')),'loan_checks':log('loans.log').strip(),
       'explorer':log('search.log').splitlines()[-1],'refused_mutations':{'wasm':seeds,'verdict':1,'explorer':mutants}},
  '3':{'commands':['bash oracle/adapter/run.sh',
          'cargo test --release --offline --locked -p exact-model -- --test-threads=1 --nocapture',
          'cargo test --release --offline --locked -p exact-explore'],
       'model_tests':tests('integrated.log'),'exact_explore_tests':tests('dependent.log'),
       'states':states,'transitions':edges,'test_faults_found':mutants}
 }}
Path('evidence.json').write_text(json.dumps(result,indent=2)+'\n')
print('wrote evidence.json')
