"""Audit the actual installation, including methods that share an ABI entry.

Compare reviewed method bodies before compiling. Replacing one with the
original method must fail at this same build step, even if every ABI name
still occurs in a different method. shared_entries.py additionally tests
return-value dependence at run time.
"""
from collections import Counter
from pathlib import Path
import re,hashlib,json

def methods(source):
    counts=Counter()
    source=re.sub(r'(?ms)^mod tests \{.*?^\}', '',source)
    for item in re.finditer(r'(?m)^( *)(?:pub(?:\(\w+\))? )?fn (\w+)(?:<|\()',source):
        indent,name=item.groups()
        counts[name]+=1
        start=source.index('{',item.end())
        end=source.index('\n'+indent+'}',start)+len(indent)+2
        yield (name,counts[name]),source[start:end]

def entries(folder):
    result={}
    with Path('coverage.csv').open() as f:
        import csv
        files=[Path(row['rust_path']).name for row in csv.DictReader(f) if row['kind']=='src']
    for file in files:
        for (name,i),body in methods((folder/file).read_text()):
            key=file[:-3]+'.'+name+(':'+str(i) if i>1 else '')
            result[key]=body
    control=(folder.parent/'control.rs').read_text()
    if 'fn control_mask(' in control:
        for (name,i),body in methods(control[control.rindex('impl Hooks {',0,control.index('fn control_mask(')):]):
            assert i==1
            result['bridge.'+name]=body
    return result

def manifest(bodies):
    return {key:hashlib.sha256(value.encode()).hexdigest() for key,value in sorted(bodies.items())}

def validate(bodies,expected):
    hashes=manifest(bodies)
    bad=[name for name in sorted(hashes.keys()|expected.keys()) if hashes.get(name)!=expected.get(name)]
    if bad:raise ValueError('unreviewed adapter bodies: '+', '.join(bad))

def check(group,rust):
    expected=json.loads(Path('oracle/entries.json').read_text())
    actual=entries(group)
    stock=entries(rust/'web/src/control')
    validate(actual,expected)
    refused=[]
    for name,body in actual.items():
        if name not in stock or stock[name]==body:continue
        # Construct one faulty installation at a time. Use the entire
        # untouched Rust body, including its own early returns.
        trial=actual.copy()
        trial[name]=stock[name]
        try:validate(trial,expected)
        except ValueError as e:
            assert str(e)=='unreviewed adapter bodies: '+name
            refused.append(name)
        else:raise AssertionError(name)
    assert refused
    return dict(methods=len(actual),replacements=len(refused),refused=sorted(refused))
