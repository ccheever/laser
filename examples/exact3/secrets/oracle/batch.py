"""Compile independent copies of mutated functions in one laser test.

Only code reachable from a changed function in the reverse call graph
needs duplication. Every affected original test still runs with its own
fresh local state. A failed test must be reported for each mutant.
"""
import re
from pathlib import Path

decl = re.compile(r'^(?:pub )?fn (\w+)\(', re.M)
call = re.compile(r'\b(\w+)\(')


def functions(source):
    for m in decl.finditer(source):
        lines = source[m.start():].splitlines()
        body = [lines[0]]
        for line in lines[1:]:
            if line and not line.startswith('\t'):
                break
            body.append(line)
        yield m[1], '\n'.join(body)


def bundle(group, body, tests):
    source = body+'\n'+tests
    chunks = dict(functions(source))
    assert len(chunks) == len(decl.findall(source))
    jobs=[]
    copies=[]
    for row in Path('oracle/mutations.tsv').read_text().splitlines():
        name, module, old, new = row.split('\t')
        if name!=group: continue
        old,new=(part.replace('\\n','\n').replace('\\t','\t') for part in (old,new))
        assert old in Path(module+'.lsrk').read_text() and body.count(old)==1, old
        if group in ("trail","lease_state"):
            # Local owner method calls are not ordinary free-function calls.
            # Copy the receiver and its helpers together with each client.
            prefix='fault'+str(len(jobs))+'_'
            owner="SecTrail" if group=="trail" else "SecHeld"
            start=body.index("fn sec_components(" if group=="trail" else "fn sec_binding_size(")
            symbols=decl.findall(source[start:])+[owner]
            pat=re.compile(r'\b('+'|'.join(symbols)+r')\b')
            def rename(m):
                word=m[0]
                if word.startswith('test_sec_'): return 'test_sec_'+prefix+word[9:]
                if word==owner: return owner+str(len(jobs))
                return prefix+word
            copies.append(pat.sub(rename,body[start:].replace(old,new)+'\n'+tests))
            jobs.append((module,old,new,prefix))
            continue
        changed = {key for key, val in functions(body) if old in val}
        assert len(changed)==1, old
        mutant=next(iter(changed))
        while True:
            next_set=changed | {k for k,v in chunks.items() if changed.intersection(call.findall(v))}
            if next_set==changed: break
            changed=next_set
        prefix='fault'+str(len(jobs))+'_'
        names={key: ('test_sec_'+prefix+key[9:] if key.startswith('test_sec_') else prefix+key)
               for key in changed}
        assert any(n.startswith('test_sec_') for n in names.values()), old
        jobs.append((module,old,new,prefix))
        for key,code in chunks.items():
            if key in names:
                copies.append(call.sub(lambda m: names.get(m[1],m[1])+'(',code.replace(old,new) if key==mutant else code))
    return source+'\n'+'\n'.join(copies)+'\n',jobs


def verify(output,jobs):
    failures=[t["name"] for t in output["entries"][0]["tests"] if t["status"]=="failed"]
    assert failures and all(n.startswith('test_sec_fault') for n in failures),failures
    results=[]
    for module,old,new,prefix in jobs:
        failed=[n for n in failures if n.startswith('test_sec_'+prefix)]
        assert failed, ('mutation survived',module,old,new)
        results.append([module,old,new,len(failed),failed[0]])
    return results
