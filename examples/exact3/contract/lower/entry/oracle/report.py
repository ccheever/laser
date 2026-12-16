"""Combine independent runs only on a common host, compiler and reference."""
import json, os
from pathlib import Path

here=Path(__file__).parent
evidence=here.parent/'evidence.json'
entry=json.loads(evidence.read_text())
constants=json.loads((here/'constants.json').read_text())
for name in ('pins','compiler','compiler_sha256','checker_sha256','host','rust'):
    assert entry[name]==constants[name],name
assert constants['rung2']['expressions']==entry['rung3']['constant_inputs']
entry['rung2']['constants']=dict(**constants['rung2'],commands=constants['commands'])
target=os.environ['CARGO_TARGET_DIR']
entry['commands']=[cmd.replace(target,'$CARGO_TARGET_DIR') for cmd in entry['commands']]
evidence.write_text(json.dumps(entry,indent=2)+'\n')
