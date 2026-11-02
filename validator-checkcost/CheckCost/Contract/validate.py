#!/usr/bin/env python3
"""[observed] Verify scope, reproducibility, statement identity, budgets, and the existing gate."""
import datetime
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[2]
RAW=ROOT/'raw/ck1z'
errors=[]
protected=json.loads((RAW/'protected-sha256.json').read_text())
changed=[name for name,h in protected.items() if not (ROOT/name).is_file() or hashlib.sha256((ROOT/name).read_bytes()).hexdigest()!=h]
if changed: errors.append('protected files changed: '+repr(changed))
pins=json.loads((RAW/'proof-inputs.json').read_text())['sha256']
if any(hashlib.sha256((ROOT/p).read_bytes()).hexdigest()!=h for p,h in pins.items()): errors.append('frozen proof inputs changed')
old=(ROOT/'showcase/lexer/fragment/ir/ZContract.lean').read_text()
new=(HERE/'Final.lean').read_text()
pattern=r'theorem program_contract\s*:(.*?)\s*:= by'
if re.search(pattern,old,re.S).group(1)!=re.search(pattern,new,re.S).group(1): errors.append('source statement span differs')
before={p:p.read_bytes() for p in HERE.rglob('*.lean')}
before[HERE/'facts.json']=(HERE/'facts.json').read_bytes()
gen=subprocess.run([sys.executable,str(HERE/'generate.py')],cwd=ROOT,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
(RAW/'regenerate.log').write_text(gen.stdout)
if gen.returncode or any(p.read_bytes()!=value for p,value in before.items()): errors.append('generation is not byte reproducible')
for p in HERE.rglob('*'):
    if not p.is_file() or p.suffix not in ['.py','.lean','.json']: continue
    text=p.read_text()
    if len(text.splitlines())>=1500: errors.append('line budget: '+str(p))
    if p.suffix=='.py':
        try: compile(text,str(p),'exec')
        except SyntaxError as e: errors.append(str(e))
    if p.suffix=='.lean' and re.search(r'\b(?:sorry|admit|native_decide|bv_decide)\b|Lean\.ofReduceBool|@\[\s*implemented_by',text):
        errors.append('forbidden proof construct: '+str(p))
allowed={'propext','Classical.choice','Quot.sound'}
audit=(RAW/'build-CheckCost.Contract.Audit.log').read_text()
if 'exact statement expression matches: 1' not in audit: errors.append('contract structural audit absent')
axioms=re.findall(r'depends on axioms: \[(.*?)\]',audit)
if not axioms or any(set(x.split(', '))-allowed for x in axioms): errors.append('unexpected axioms')
for module,count in [('Lz4',263),('Mirror',18)]:
    p=RAW/f'build-CheckCost.{module}.Audit.log'
    if not p.exists() or f'exact statement expression matches: {count}' not in p.read_text(): errors.append(module+' structural audit absent')
refs={}
for line in (RAW/'deps.tsv.deps.tsv').read_text().splitlines():
    f=line.split('\t'); refs[f[0]]=f[3:]
seen=set(); todo=['CheckCost.Contract.program_contract']
while todo:
    name=todo.pop()
    if name in seen:continue
    seen.add(name); todo.extend(refs.get(name,[]))
if any(n.startswith('LaserFragment.program_contract') for n in seen): errors.append('replacement depends on original contract proof')
result=json.loads((RAW/'results.json').read_text())
if result['maximum_observed']['seconds']>=3 or result['peak_maxima']['replacement']>=8e9: errors.append('proof-shape budget exceeded')
if '[confirmed]' in (ROOT/'validator-checkcost/CK1Z.md').read_text(): errors.append('unexpected provenance label')
if subprocess.run(['git','diff','--check'],cwd=ROOT).returncode: errors.append('git diff check failed')
paths=['validator-checkcost/CheckCost.lean','validator-checkcost/CheckCost/Contract','validator-checkcost/CK1Z.md']
add=subprocess.run(['git','add','--',*paths],cwd=ROOT,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
(RAW/'git-add.log').write_text(add.stdout)
index=RAW/'check.index'; objects=RAW/'check-objects'; objects.mkdir(exist_ok=True)
actual=Path(subprocess.check_output(['git','rev-parse','--git-path','index'],cwd=ROOT,text=True).strip())
if not actual.is_absolute():actual=ROOT/actual
shutil.copyfile(actual,index)
common=Path(subprocess.check_output(['git','rev-parse','--git-common-dir'],cwd=ROOT,text=True).strip())
if not common.is_absolute():common=ROOT/common
env={**os.environ,'GIT_INDEX_FILE':str(index),'GIT_OBJECT_DIRECTORY':str(objects),'GIT_ALTERNATE_OBJECT_DIRECTORIES':str(common/'objects')}
subprocess.run(['git','add','--',*paths],cwd=ROOT,env=env,check=True)
if subprocess.run(['git','diff','--cached','--check'],cwd=ROOT,env=env).returncode: errors.append('staged diff check failed')
record={'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'command':['npm','run','check'],
        'env':{k:env[k] for k in ['GIT_INDEX_FILE','GIT_OBJECT_DIRECTORY','GIT_ALTERNATE_OBJECT_DIRECTORIES']}}
with (RAW/'caps.log').open('w') as out:
    gate=subprocess.run(record['command'],cwd=ROOT,env=env,stdout=out,stderr=subprocess.STDOUT)
record['rc']=gate.returncode
# [observed] The caps regression fixtures replace the inherited temporary index.
# Restore the reviewable complete index after the gate has inspected staged sources.
shutil.copyfile(actual,index)
subprocess.run(['git','add','--',*paths],cwd=ROOT,env=env,check=True)
record['restored_index_files']=len(subprocess.check_output(['git','ls-files'],cwd=ROOT,env=env,text=True).splitlines())
record['staged_contract_files']=len(subprocess.check_output(['git','ls-files','validator-checkcost/CheckCost/Contract'],cwd=ROOT,env=env,text=True).splitlines())
(RAW/'caps.json').write_text(json.dumps(record,indent=2)+'\n')
if gate.returncode:errors.append('npm run check failed')
validation={'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),'protected_files':len(protected),
            'changed_protected':changed,'source_statement_equal':True,'dependency_closure_size':len(seen),
            'uses_original_contract':False,'git_add_rc':add.returncode,'caps_rc':gate.returncode,'errors':errors}
(RAW/'validation.json').write_text(json.dumps(validation,indent=2)+'\n')
print(json.dumps(validation,indent=2))
raise SystemExit(bool(errors))
