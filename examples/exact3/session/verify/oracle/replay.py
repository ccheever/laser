"""Generate executable K assertions only from recorded input/output pairs."""
import json
from pathlib import Path
import re

groups = {
    'canonical':['vendor/base/digest.lsrk','canonical.lsrk'],
    'index':['index.lsrk'],
    'statics':['vendor/base/text.lsrk','statics.lsrk'],
    'inventory':['vendor/base/fields.lsrk','vendor/base/number.lsrk',
                 'vendor/base/text.lsrk','inventory.lsrk'],
}

def literal(data):
    if isinstance(data,str):
        data=data.encode()
    return 'b"' + ''.join('\\x%02x' % x for x in data) + '"'

def records(name):
    return [json.loads(row) for row in Path(f'oracle/{name}.jsonl').read_bytes().splitlines()]

def cases(group):
    if group=='canonical':
        for core,key,force,expected,digest in records('vectors'):
            yield (f'vfy_compare(core: {literal(core)}, present: {str(key is not None).lower()}, '
                   f'key: {literal(key or [])}, force: {str(force).lower()}, expected: {literal(expected)}, '
                   f'sha: {literal(digest)})')
    elif group=='statics':
        for source,expected in records('scan'):
            yield f'vfy_scan_case(source: {literal(source)}, expected: {literal(expected)})'
    elif group=='inventory':
        for path,name,tag in records('inventory'):
            yield f'vfy_static_class(path: {literal(path)}, name: {literal(name)})=={tag}'
            yield f'vfy_static_class(path: {literal(path)}, name: b"-")==0'
            yield f'vfy_static_class(path: b"-", name: {literal(name)})==0'

def trace(stream):
    rows=records("index")
    stored=[]
    print("@export_abi\npub fn test_vfy_trace() -> bool:",file=stream)
    for field,kind,size in [('job','u64',6),('heads','u32',16),('links','u32',16),('hashes','u32',16)]:
        print(f'  var {field}: FixedArray[{kind}, {size}]=fixed_new()',file=stream)
    for i,(digest,data,found,merges,collisions) in enumerate(rows):
        calls=[([],[],0)]
        for row,(old_digest,old_data,old_id) in enumerate(stored):
            calls.append((old_digest,old_data,old_id))
            if old_id==found: break
        for step,(previous,payload,index) in enumerate(calls):
            status=2 if step+1<len(calls) else (4 if found is None else 3)
            print(f'  if vfy_index(edit job: job.as_mut_slice(), edit heads: heads.as_mut_slice(), '
                  f'edit links: links.as_mut_slice(), edit hashes: hashes.as_mut_slice(), '
                  f'digest: {literal(digest)}, bytes: {literal(data)}, saved_digest: {literal(previous)}, '
                  f'saved: {literal(payload)}, index: {index})!={status}: return false',file=stream)
            if status==2: print(f'  if job[3]!={step+1}: return false',file=stream)
        if found is None: stored.append((digest,data,i))
        else: print(f'  if job[5]!={found}: return false',file=stream)
        print(f'  if job[0]!={len(stored)} or job[1]!={merges} or job[2]!={collisions}: return false',file=stream)
    print('  return true',file=stream)
    return len(rows)

def join(program,tests,group=None):
    selected = [group] if group else list(groups)
    sources = list(dict.fromkeys(p for key in selected for p in groups[key]))
    lines = [line.expandtabs(2) for p in sources for line in Path(p).read_text().splitlines()
             if not line.startswith('from ')]
    src = '\n'.join(lines)+'\n'
    names = re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)',src,re.M)
    assert len(names)==len(set(names))
    program.write_text(src)
    counts = {}
    with tests.open('w') as stream:
        print(src,file=stream)
        for key in selected:
            file = {'canonical':'tests','statics':'scan_tests'}.get(key,key+'_tests')
            print(Path(f'oracle/{file}.lsrk').read_text(),file=stream)
            if key=='index':
                counts[key]=trace(stream)
                continue
            samples=list(cases(key))
            counts[key]=len(samples)
            for i,expr in enumerate(samples):
                print('@export_abi',file=stream)
                print(f'pub fn test_vfy_{key}_{i}() -> bool:',file=stream)
                print(f'  return {expr}',file=stream)
    return counts
