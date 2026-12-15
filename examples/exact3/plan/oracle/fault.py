"""Replay a kmutate copy against a successful check's immutable Rust inputs."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys

root = Path.cwd()
oracle = root/'oracle'
work = Path(os.environ['PLAN_VECTORS'])
target = Path(sys.argv[1])
name = target.stem

def source(parts):
    return '\n'.join(re.sub(r'(?m)^from .* import .*\n','',(root/(p+'.lsrk')).read_text()) for p in parts)+'\n'

def pinned(path,sha):
    data = path.read_bytes()
    assert hashlib.sha256(data).hexdigest()==sha,path
    return data

def emit(script,cwd,*args):
    return subprocess.check_output([sys.executable,script,*args],cwd=cwd,text=True)

def envelope():
    src = root/'envelopes'
    vectors = Path(os.environ['PLAN_ENVELOPES'])
    proof = json.loads((src/'evidence.json').read_text())
    parts = ['vendor/base/text','types','reader','writer']
    if name=='fields':
        data = pinned(vectors/'fields.bin',proof['fields']['sha256'])
        literal = ''.join(f'\\x{b:02x}' for b in data)
        body = source(parts+['envelopes/fields','envelopes/oracle/fields','envelopes/oracle/loans'])
        return body+f'pub fn test_plan_env_wire() -> bool:\n\tfacets no_gc, fuel\n\treturn plan_env_trace(b"{literal}")\n'
    parts[1:1] = ['vendor/base/number','vendor/base/digest','vendor/base/json']
    parts += ['schema/'+s for s in ('cursor','hash','json','digest','codec')]
    parts += ['envelopes/'+s.removesuffix('.lsrk') for s in (src/'order').read_text().split()]
    rows = json.loads(pinned(vectors/'cases.json',proof['cases']['sha256']))
    for i,row in enumerate(rows):
        case = vectors/f'case-{i}'
        pinned(case/'input.bin',row['input'])
        for filename,sha in row['output'].items():
            pinned(case/filename,sha)
    pinned(vectors/'kernels.json',proof['kernels']['sha256'])
    checks = source(parts+['envelopes/oracle/limits'])
    return checks+''.join(emit(src/'oracle'/script,vectors) for script in ('embed.py','kernel.py','body.py'))

def core():
    parts = ['vendor/base/text','types','reader']
    if name in ('entry','reader','types'):
        parts += ['entry','oracle/types_test','oracle/read_test','oracle/entry_test','oracle/replay']
        part = 'entry' if name=='entry' else 'read'
    elif name=='writer':
        parts += ['writer','oracle/write_test']
        part = 'write'
    else:
        assert name in ('debug','pool')
        parts += ['writer','debug','pool','oracle/pool_test']
        part = 'pool'
    key = part+'.bin'
    expected = json.loads((root/'evidence.json').read_text())['vectors_sha256']
    pinned(work/key,expected[key])
    return source(parts)+emit(oracle/'embed.py',work,part)

code = envelope() if target.parent.name=='envelopes' else core()
path = root/'fault.lsrk'
if target.parent.name=='envelopes' and name!='fields' or name in ('reader','types'):
    # Full generator and reader fixtures are expensive in Pilot. The ordinary
    # gate runs all three arms. This extra sweep compares the same vectors
    # in one native call and propagates the first failing test as a status.
    tests = re.findall(r'(?m)^pub fn (test_plan_\w+)\(',code)
    assert tests
    code += '\npub fn plan_fault() -> u32:\n\tfacets no_gc, fuel\n'
    for i,test in enumerate(tests,1):
        code += f'\tif not {test}(): return {i}\n'
    path.write_text(code+'\treturn 0\n')
    output = subprocess.check_output([os.environ['LASER'],'run',path,'--entry','plan_fault','--release'],text=True)
    index = int(output.strip())
    if index:
        sys.exit(tests[index-1])
    sys.exit(0)
path.write_text(code)
sys.exit(subprocess.call([os.environ['LASER'],'test',path,'--target=native64']))
