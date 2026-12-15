"""Account for measured group gates and code size after the full joined check."""
import csv
import hashlib
import json
from collections import Counter
from pathlib import Path

def read(path):
    data=json.loads(Path(path).read_text())
    assert not data.get('failure'),path
    return data

def sizes():
    counts=Counter()
    for path in Path('.').rglob('*'):
        if 'vendor' in path.parts or not path.is_file():
            continue
        kind=path.suffix
        if kind=='.lsrk':
            label='K oracle' if 'oracle' in path.parts else (
                'Shared declarations' if path.name=='types.lsrk' else 'K implementation')
        elif kind in ('.rs','.py'):
            role='adapter' if 'adapter' in path.parts else 'oracle and checks'
            label=('Rust ' if kind=='.rs' else 'Python ')+role
        elif kind in ('.sh','.cjs') or path.name=='clang':
            label='Shell and Node'
        else:
            continue
        counts[label]+=len(path.read_text().splitlines())
    print('| Source | Lines |\n|---|---:|')
    for label,n in sorted(counts.items()):
        print(f'| {label} | {n:,} |')


def gates():
    root=read('evidence.json')
    join=root['joined']
    overlay=read('overlay.json')
    assert overlay['joined']['sha256']==join['sha256']
    assert all(root[k]==overlay[k] for k in ('rust_pin','compiler_pin','compiler_sha256','host','rustc'))
    reached=overlay['rung3']['observed']
    assert all(reached.values()) and overlay['rung3']['observe']['passed']>0
    assert set(reached)=={f for functions in overlay['rung3']['adapters'].values() for f in functions}
    tables=csv.DictReader(open('GROUPS.tsv'),delimiter='\t')
    total=Counter()
    print('| Group | K vectors | Generated | Mutations refused | Omitted calls caught | File-host passed | SQLite passed |')
    print('|---|---:|---:|---:|---:|---:|---:|')
    for entry in tables:
        name=entry['group']
        assert join['groups'][name]=='passed',name
        path=Path(name,'evidence.json')
        assert hashlib.sha256(path.read_bytes()).hexdigest()==join['group_evidence'][name],name
        ev=read(path)
        assert all(root[key]==ev[key] for key in ('rust_pin','compiler_pin','compiler_sha256','host','rustc'))
        diff,tests=ev['rung2'],ev['rung3']
        assert diff['tests'] and diff['rejected'] and tests['passed']
        if name=='core':
            omitted=len(tests['bypass']['rejected'])
            generated=tests['generated_paths']
        else:
            functions=set(tests['observed'])
            assert all(tests['observed'].values()) and functions==set(diff['omission_rejected'])
            assert functions==set(overlay['rung3']['adapters'][name])
            omitted=len(functions)
            generated=sum(diff['generated'].values())
        numbers=[diff['vectors'],generated,len(diff['rejected']),omitted,
                 tests['exact-store-file-host']['passed'],tests['exact-store-sqlite']['passed']]
        print('| '+name+' | '+' | '.join(f'{n:,}' for n in numbers)+' |')
        total.update(dict(enumerate(numbers[:4])))
    print('Across independent comparisons',list(total.values()))


if __name__=='__main__':
    sizes()
    gates()
