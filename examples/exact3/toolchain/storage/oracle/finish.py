"""Attach the separately compiled boundary probes to the same storage run."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

root = Path.cwd()
src = root/'storage'
work = Path(os.environ['CARGO_TARGET_DIR'])/'xtc/storage'
main = work/'evidence.json'
report = json.loads((work/'main.json').read_text())
edges = json.loads((work/'edges.json').read_text())
for key in ('host','compiler','rust','source_sha256','modules'):
    assert report[key] == edges[key],key
assert report['passed'] and edges['passed']
assert report['rust'] == os.environ['EXACT3_PIN']
version = subprocess.check_output([os.environ['LASER'],'--version'],text=True).strip()
assert 'git='+report['compiler'] in version.split(),version
assert report['rustc'] == subprocess.check_output(['rustc','--version'],text=True).strip()

# Reject stale reports when a merge races either half of the run.
sys.path.insert(0,str(root/'oracle'))
from graph import assemble

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

with tempfile.TemporaryDirectory(dir=work/'tmp') as tmp:
    tmp = Path(tmp)
    code = assemble(root,tmp,{'storage'})
    assert hashlib.sha256(code.encode()).hexdigest() == report['source_sha256']
    for name, expected in report['modules'].items():
        assert digest(tmp/name) == expected,name
assert digest(src/'oracle/vectors.jsonl') == report['rungs']['2']['sha256']
assert digest(src/'oracle/seeds.json') == report['rungs']['2']['seeds_sha256']
for name, field in [('edges.lsrk','tests_sha256'), ('edge-seeds.json','seeds_sha256')]:
    assert digest(src/'oracle'/name) == edges[field]
assert edges['refused'] == len(json.loads((src/'oracle/edge-seeds.json').read_text()))
assert edges['three_arm'] == edges['wasm32'] and edges['three_arm'] > 0
# Compare the diagnostic too. Equal failing test names alone would
# hide a different overlay refusal in the same fixture.
integration = report['rungs']['3']
failed = [item for item in integration['commands'] if item['exit']]
if failed:
    assert len(failed)==2 and [row['leg'] for row in failed]==['stock','overlay']
    for row in failed:
        assert row['package']=='exact-cli' and row['exit']==101
        assert row['failures']==['every_cli_id_is_produced_by_its_fixture']
        assert not row['build_errors']
    messages = [[line for line in row['output'] if 'compatibility check' in line] for row in failed]
    assert messages[0]==messages[1] and len(messages[0])==2
    assert 'failed the compatibility check' in messages[0][0]
    assert 'failed the persisted-state compatibility check' in messages[0][1]
    assert not integration['qualified']
sys.path.insert(0,str(src/"oracle"))
from collect_sweep import verify
from fixed import fixed
report['mutation_samples'] = verify()
for stem, count in report['mutation_samples']['samples'].items():
    if (src/'oracle/fixed'/(stem+'.lsrk')).is_file():
        fixed(stem,full=True)
from nt import probe
report["nt_portable"] = probe(work)
from answers import controls
report["answer_controls"] = controls(work)
report['compiler_version'] = version
report['boundary_probes'] = edges
main.write_text(json.dumps(report,indent=2)+'\n')
print('storage evidence',main,flush=True)
print('storage differential passed, integration:', report['rungs']['3']['status'])
