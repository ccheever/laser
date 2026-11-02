#!/usr/bin/env python3
"""[observed] Check source preservation, proof audit logs and the repository gate."""
import datetime
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import time

PKG = Path(__file__).resolve().parent
ROOT = PKG.parent
RAW = ROOT / 'raw/ck1a'


def execute(command, env=None, log=None):
    result = subprocess.run(command, cwd=ROOT, env=env, text=True,
                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    if log:
        (RAW / log).write_text(result.stdout)
    return result


before = json.loads((RAW / 'validator-before.json').read_text())
changed = [name for name, digest in before.items()
           if not (ROOT / name).is_file() or hashlib.sha256((ROOT / name).read_bytes()).hexdigest() != digest]
assert not changed, changed
files = [p for p in PKG.rglob('*') if p.is_file() and '.lake' not in p.parts and '__pycache__' not in p.parts]
lengths = {str(p.relative_to(ROOT)): len(p.read_text().splitlines()) for p in files}
assert max(lengths.values()) < 1500, lengths
for p in files:
    if p.suffix == '.py':
        compile(p.read_text(), str(p), 'exec')

records = json.loads((PKG / 'facts.json').read_text())
expected = {r['new'] for r in records} | {'CheckCost.Lz4.' + s for s in
                                       ['decoded_eq', 'table_eq', 'array_lookup_eq', 'tree_array', 'lookup_eq']}
axioms = {}
for path in RAW.glob('build-CheckCost*.log'):
    for name, names in re.findall(r"^'([^']+)' depends on axioms: \[([^\]]*)\]", path.read_text(), re.M):
        axioms[name] = [s.strip() for s in names.split(',') if s.strip()]
assert expected <= axioms.keys(), expected - axioms.keys()
assert all(set(axioms[n]) <= {'propext', 'Quot.sound', 'Classical.choice'} for n in expected)
assert 'exact statement expression matches: 263' in (RAW / 'build-CheckCost.Lz4.Audit.log').read_text()
(RAW / 'axioms.json').write_text(json.dumps({n: axioms[n] for n in sorted(expected)}, indent=2) + '\n')

stage = execute(['git', 'add', 'validator-checkcost'], log='git-add.log')
common = Path(execute(['git', 'rev-parse', '--git-common-dir']).stdout.strip())
if not common.is_absolute():
    common = ROOT / common
objects = RAW / 'check-objects'
objects.mkdir(exist_ok=True)
env = {**os.environ, 'GIT_INDEX_FILE': str(RAW / 'check.index'),
       'GIT_OBJECT_DIRECTORY': str(objects), 'GIT_ALTERNATE_OBJECT_DIRECTORIES': str(common / 'objects')}
assert execute(['git', 'read-tree', 'HEAD'], env).returncode == 0
assert execute(['git', 'add', 'validator-checkcost'], env).returncode == 0
assert execute(['git', 'diff', '--cached', '--check'], env, 'diff-check.log').returncode == 0
command = ['npm', 'run', 'check']
meta = dict(command=command, cwd=str(ROOT),
            env={k: env[k] for k in ['GIT_INDEX_FILE', 'GIT_OBJECT_DIRECTORY', 'GIT_ALTERNATE_OBJECT_DIRECTORIES']},
            utc=datetime.datetime.now(datetime.timezone.utc).isoformat(),
            uptime=execute(['uptime']).stdout.strip())
start = time.monotonic()
check = execute(command, env, 'caps.log')
meta.update(rc=check.returncode, seconds=time.monotonic()-start, uptime_end=execute(['uptime']).stdout.strip())
(RAW / 'caps.json').write_text(json.dumps(meta, indent=2) + '\n')
validation = dict(validator_files=len(before), changed_validator_files=changed,
                  max_delivered_lines=max(lengths.values()), file_lines=lengths,
                  axiom_audit_count=len(expected), stage_rc=stage.returncode, check_rc=check.returncode,
                  utc=datetime.datetime.now(datetime.timezone.utc).isoformat())
(RAW / 'validation.json').write_text(json.dumps(validation, indent=2) + '\n')
print(json.dumps({k: v for k, v in validation.items() if k != 'file_lines'}, indent=2))
print(check.stdout)
assert check.returncode == 0
