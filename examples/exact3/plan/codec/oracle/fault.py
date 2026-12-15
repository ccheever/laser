"""Replay a kmutate copy against the inputs from a full codec check."""
import gzip
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
from replay import read,prepare,structures,validations,lifetime,options

src=Path(__file__).resolve().parents[1]
plan=src.parent
oracle=src/'oracle'
name=Path(sys.argv[1]).stem
laser=os.environ['LASER']
vectors=Path(os.environ['PLAN_CODEC_VECTORS'])
proof=json.loads((src/'evidence.json').read_text())
work=Path(tempfile.mkdtemp(dir=Path.cwd()))
schema=gzip.decompress((plan/'schema/inputs/format.json.gz').read_bytes())

def join(names):
    return ''.join(re.sub('(?m)^from .*\n','',(plan/(n+'.lsrk')).read_text())+'\n' for n in names.split())

def pinned(path,want):
    assert hashlib.sha256(path.read_bytes()).hexdigest()==want,path

if name=='generate':
    (work/'format.json').write_bytes(schema)
    body=join('types schema/vendor/base/text schema/vendor/base/number schema/vendor/base/json '
              'schema/vendor/base/digest schema/cursor schema/hash schema/json schema/digest '
              'schema/codec schema/validate codec/generate')
    (work/'generator.lsrk').write_text(body)
    subprocess.run([laser,'build','generator.lsrk','--target=wasm32','--release','-o','generator.wasm'],cwd=work,check=True)
    subprocess.run(['node',oracle/'emit.js'],cwd=work,check=True)
    pinned(work/'layout.bin',proof['descriptors']['sha256'])
    sys.exit(0)

inputs=vectors/'format-inputs'
extra=vectors/'extra'
if name in ('layout','tables'):
    from lookups import tests
    body=join('types schema/wire generated/constants codec/layout codec/tables')+tests((oracle/'ids.txt').read_text())+(oracle/'mask.lsrk').read_text()
elif name in ('rank','structure'):
    body=structures(inputs,extra)
elif name=='validate':
    body=validations(inputs,json.loads(schema),extra)
else:
    rows=list(read(inputs))+list(read(extra))
    probe=prepare(rows,json.loads(schema),work)
    pinned(work/'probes.bin',proof['native']['input_sha256'])
    pinned(work/'expected.txt',proof['native']['output_sha256'])
    body=(work/'wire.lsrk').read_text()
    if name=='write':
        from source import source
        entries='\n'.join((oracle/file).read_text() for file in ('probe.lsrk','structure.lsrk','options.lsrk'))
        cases=options(extra,json.loads(schema))
        assert body.startswith(probe)
        body=source(entries)+'\n'+body[len(probe):]+'\n'+cases[cases.index('pub fn test_plan_options_'):]
    if name=='owned':
        from source import source
        entries='\n'.join((oracle/file).read_text() for file in ('probe.lsrk','lifetime.lsrk'))
        assert body.startswith(probe)
        body=lifetime(rows).splitlines()[0]+'\n'+source(entries)+'\n'+body[len(probe):]

# The full gate runs all arms. This supplemental sweep executes the same
# vectors in the native build and reports the first affected case.
names=re.findall(r'(?m)^pub fn (test_plan_\w+)\(',body)
assert names
body+='\npub fn plan_codec_fault() -> u32:\n\tfacets no_gc, fuel\n'
for i,test in enumerate(names,1):
    body+=f'\tif not {test}(): return {i}\n'
(work/'fault.lsrk').write_text(body+'\treturn 0\n')
output=subprocess.check_output([laser,'run','fault.lsrk','--entry','plan_codec_fault','--release'],cwd=work,text=True)
index=int(output.strip())
if index:
    sys.exit(names[index-1])
