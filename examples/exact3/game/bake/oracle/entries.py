"""Check the installed Rust entry points against a reviewed manifest.

Check each source variant with exactly one original function restored.
This catches a missing or edited call site even if a different function
calls the same K symbol. Runtime ABI and outcome checks are separate.
"""
import hashlib, json, re
from pathlib import Path

def functions(source):
    # Rust's matching brace, ignoring braces in strings and comments.
    head=re.compile(r'(?m)^[ \t]*(?:pub(?:\([^)]*\))?\s+)?(?:unsafe\s+)?fn\s+(\w+)\b(?:\[[^]]*\]|[^;{}\[])*\{')
    tokens=re.compile(r'//[^\n]*|/\*.*?\*/|"(?:[^"\\]|\\.)*"|[{}]',re.S)
    occurrences={}
    for m in head.finditer(source):
        depth=1
        for t in tokens.finditer(source,m.end()):
            depth+=(t[0]=='{')-(t[0]=='}')
            if not depth:
                key=m[1]+'#'+str(occurrences.get(m[1],0))
                occurrences[m[1]]=occurrences.get(m[1],0)+1
                yield key,source[m.end():t.start()]
                break

def entries(crate,reference):
    result={}
    for folder in ('src','examples'):
        for original in sorted((reference/folder).glob('*.rs')):
            rel=original.relative_to(reference)
            installed=(crate/rel).read_text()
            stock=dict(functions(original.read_text()))
            for key,body in functions(installed):
                if not re.search(r'\b(?:ct|ns|gb|rc|gm)_\w+\(',body): continue
                result[str(rel)+'/'+key]=(body,stock.get(key))
    return result

def digest(body):
    return hashlib.sha256(body.encode()).hexdigest()

def mismatches(expected,crate,reference):
    actual={name:digest(body) for name,(body,_) in entries(crate,reference).items()}
    return {name for name in actual.keys()|expected.keys() if actual.get(name)!=expected.get(name)}

def verify_entries(oracle,crate,reference,game,package):
    import subprocess
    expected=json.loads((oracle/'entries.json').read_text())
    changed=mismatches(expected,crate,reference)
    assert expected and not changed, f'Unreviewed Rust adapter bodies: {changed}'
    controls=[]
    for name,(body,rust) in entries(crate,reference).items():
        rel,key=name.rsplit('/',1)
        file=crate/rel
        src=file.read_text()
        assert src.count(body)==1, name
        target=['--lib']
        if rel.startswith('examples/'): target=['--example',file.stem]
        if rel=='src/main.rs': target=['--bin',package]
        cmd=['cargo','build','--offline','--locked','-p',package,*target]
        def build(replacement):
            file.write_text(src.replace(body,replacement,1))
            return subprocess.run(cmd,cwd=game,text=True,capture_output=True)
        try:
            # A restored body may need fields or helpers removed by the port.
            # In that case also compile a bypass that stops at the entry.
            how='stock'
            if rust is not None:
                result=build(rust)
                if result.returncode:
                    assert 'error[E' in result.stderr,result.stderr[-2000:]
                    how='incompatible'
            else:
                how='glue'
            if how!='stock':
                result=build('panic!("skipped adapter entry")')
            assert not result.returncode,result.stderr[-2000:]
            rejected=mismatches(expected,crate,reference)
            assert rejected=={name}, (name,rejected)
            controls.append(dict(entry=name,variant=how,command=' '.join(cmd)))
            print('Build refused by source check:',name,how,flush=True)
        finally:
            file.write_text(src)
    assert not mismatches(expected,crate,reference)
    return dict(entries=len(expected),refused=len(controls),builds=controls,
                manifest=digest((oracle/'entries.json').read_text()))
