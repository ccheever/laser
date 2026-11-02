#!/usr/bin/env python3
"""[observed] Preserve existing sources; audit generated spans; run caps with all new files visible."""
import datetime
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
RAW = ROOT / 'raw/ck1m'
baseline = json.loads((RAW/'baseline.json').read_text())
changed = [f for f, digest in baseline.items() if hashlib.sha256((ROOT/f).read_bytes()).hexdigest()!=digest]
assert not changed, changed
facts = json.loads((HERE/'facts.json').read_text())
replacement_source = (HERE/'Snapshots.lean').read_text()
for fact in facts:
    name = fact['original'].rsplit('.', 1)[1]
    pattern = r'theorem '+name+r'\s*:(.*?):= by'
    original = re.search(pattern, (ROOT/fact['source']).read_text(), re.S).group(1)
    replacement = re.search(pattern, replacement_source, re.S).group(1)
    assert original == replacement, name
    assert hashlib.sha256(original.rstrip().encode()).hexdigest() == fact['statement_sha256'], name
before = {p: p.read_bytes() for p in [HERE/'Snapshots.lean', HERE/'Audit.lean', HERE/'facts.json']}
subprocess.run([sys.executable, str(HERE/'generate.py')], cwd=ROOT, check=True)
assert all(p.read_bytes() == content for p, content in before.items())
for p in HERE.iterdir():
    if not p.is_file():
        continue
    text = p.read_text()
    assert len(text.splitlines()) < 1500, p
    if p.suffix == '.py':
        compile(text, str(p), 'exec')
    if p.suffix == '.lean':
        assert not re.search(r'\b(?:sorry|native_decide|bv_decide)\b|Lean\.ofReduceBool|@\[implemented_by', text), p
allowed = {'propext', 'Classical.choice', 'Quot.sound'}
for log in RAW.glob('build-CheckCost.Mirror.*.log'):
    for axiom_list in re.findall(r'depends on axioms: \[(.*?)\]', log.read_text()):
        assert set(axiom_list.split(', ')) <= allowed, (log, axiom_list)
assert 'exact statement expression matches: 18' in (RAW/'build-CheckCost.Mirror.Audit.log').read_text()
assert 'exact statement expression matches: 263' in (RAW/'build-CheckCost.Lz4.Audit.log').read_text()
assert subprocess.run(['git','diff','--check'],cwd=ROOT).returncode == 0
paths = ['validator-checkcost/CheckCost.lean', 'validator-checkcost/CheckCost/Mirror', 'validator-checkcost/CK1M.md']
add = subprocess.run(['git','add','--',*paths],cwd=ROOT,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
(RAW/'git-add.log').write_text(add.stdout)
index = RAW/'check.index'
objects = RAW/'check-objects'
objects.mkdir(exist_ok=True)
actual_index = Path(subprocess.check_output(['git','rev-parse','--git-path','index'],cwd=ROOT,text=True).strip())
if not actual_index.is_absolute():
    actual_index = ROOT/actual_index
shutil.copyfile(actual_index,index)
common = Path(subprocess.check_output(['git','rev-parse','--git-common-dir'],cwd=ROOT,text=True).strip())
if not common.is_absolute():
    common = ROOT/common
env = {**os.environ, 'GIT_INDEX_FILE':str(index), 'GIT_OBJECT_DIRECTORY':str(objects),
       'GIT_ALTERNATE_OBJECT_DIRECTORIES':str(common/'objects')}
subprocess.run(['git','add','--',*paths],cwd=ROOT,env=env,check=True)
subprocess.run(['git','diff','--cached','--check'],cwd=ROOT,env=env,check=True)
record = {'command':['npm','run','check'], 'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(),
          'env':{k:v for k,v in env.items() if k.startswith('GIT_')}}
with (RAW/'caps.log').open('w') as out:
    caps = subprocess.run(record['command'],cwd=ROOT,env=env,stdout=out,stderr=subprocess.STDOUT)
record['rc'] = caps.returncode
(RAW/'caps.json').write_text(json.dumps(record,indent=2)+'\n')
summary = add.stdout.strip().splitlines()[-1] if add.stdout.strip() else 'staging succeeded'
validation = {'baseline_files':len(baseline), 'changed_existing_files':changed,
              'source_statement_matches':len(facts), 'caps_rc':caps.returncode,
              'git_add_rc':add.returncode, 'git_add_summary':summary,
              'utc':datetime.datetime.now(datetime.timezone.utc).isoformat()}
(RAW/'validation.json').write_text(json.dumps(validation,indent=2)+'\n')
print(json.dumps(validation,indent=2))
raise SystemExit(caps.returncode)
