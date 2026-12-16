"""Scope the mutation sample by source and by its operation vectors."""
import hashlib
import json
from pathlib import Path

# Include indirect users of shared writers. A new file, like writer.lsrk,
# defaults to the complete corpus until its operation set is known.
operations = {
    'ancestry': [74], 'index': [73], 'segments': [72], 'candidates': [66], 'literal_data': range(67,71),
    'arms': [10,11,23], 'bake': [45,46,47,48,49,60], 'bindings': [31,32],
    'cache': [63], 'column': [6,7,8,9], 'environment': range(53,60),
    'factories': range(20,29), 'kept': [61], 'links': [34,64,75],
    'markup': [26,30,43,50,52,65], 'metrics': [33], 'rows': range(40,45),
    'shapes': [50,51,52,61,62], 'sites': [62], 'views': range(1,6),
}
folder=Path('oracle/kmutate')
manifest=folder/'inputs.json'


def inputs(name,read=Path.read_bytes):
    ops=operations.get(Path(name).stem)
    def vectors(file):
        lines=read(Path('oracle')/file).splitlines(keepends=True)
        return b''.join(line for line in lines if ops is None or int(line.split(b'\t')[0]) in ops)
    def test(file):
        data=read(Path('oracle')/file)
        # The only runner change for existing ops was staging four new
        # imports. Preserve their test fingerprints across that change.
        if file=='mutate.py' and ops is not None and max(ops)<66:
            data=data.replace(b",'plan_view.lsrk','radix.lsrk','pull.lsrk','json.lsrk'",b"")
        return data
    return dict(source=hashlib.sha256(read(Path(name))).hexdigest(),
                vectors=hashlib.sha256(vectors('vectors.tsv')+vectors('refusals.tsv')).hexdigest(),
                tests=hashlib.sha256(b''.join(test(file)
                    for file in ('private.lsrk','mutate.py','wasm.mjs'))).hexdigest())


def dependencies():
    paths=[Path('../types.lsrk'),Path('../shared/plan_view.lsrk'),
           *sorted(Path('../vendor/base/006').glob('*.lsrk')),
           *sorted(Path('vendor/base').glob('*.lsrk'))]
    return {str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in paths}


def record(name,pin,path,fast=True):
    data=dict(compiler=pin,**inputs(name),sample=hashlib.sha256(path.read_bytes()).hexdigest(),
              dependencies=dependencies())
    if fast:
        data['fast']=hashlib.sha256(Path('oracle/fast.py').read_bytes()).hexdigest()
    data['identity']=hashlib.sha256(json.dumps(data,sort_keys=True).encode()).hexdigest()
    return data


def verified(files):
    saved=json.loads(manifest.read_text()) if manifest.exists() else {}
    valid={}
    for name in files:
        sample=folder/(name+'.tsv')
        if name in saved and sample.exists():
            if saved[name]==record(name,saved[name]['compiler'],sample,fast='fast' in saved[name]):
                valid[name]=saved[name]
    return valid
