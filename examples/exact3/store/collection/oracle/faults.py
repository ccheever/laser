"""Run the vector tests that call into one file, in a kmutate copy."""
from pathlib import Path
import os,sys,re,subprocess,tempfile
code=Path('oracle/check.py').read_text()
exec(code[:code.index('ex=workspace(stock)')])
exec(code[code.index('number=Path('):code.index("module.write_text(src)")])
exec(code[code.index('spans=Path('):code.index("owner=s/'spans.lsrk'")])
exec(code[code.index("writes='"):code.index("wsrc=s/'writes.lsrk'")])
vectors=Path('oracle/vectors.txt').read_text()
exec(code[code.index('from collections import defaultdict'):code.index('wseeds=')])
exec(code[code.index("rows=cases['span']"):code.index('span_seeds=')])
exec(code[code.index('for name,rows in cases.items()'):code.index("replay=s/'replay.lsrk'")])
def compare(program):
    path=Path('fault.lsrk')
    path.write_text(program)
    subprocess.run([laser,'test',path,'--target=native64'],check=True)
file=Path(sys.argv[1])
if file.name=='buffers.lsrk':
    import buffers
    compare(buffers.source()+Path('oracle/empty.lsrk').read_text())
    compare(buffers.source()+buffers.tests(cases,literal))
elif file.name in ['bytes.lsrk','spans.lsrk','point.lsrk']:
    if file.name!='point.lsrk':compare(spans+span_test)
    if file.name!='spans.lsrk':compare(writes+wtest)
    if file.name!='bytes.lsrk':
        import owners
        owners.fault(laser,spans,writes,run)
else:
    # Retain each test that transitively uses any item in this file,
    # then close over all definitions used by each such test.
    pat=r'^(?:@export_abi\n)?(?:(?:pub )?(?:fn|const|record|sum) )(\w+)'
    items=set(re.findall(pat,file.read_text(),re.M))
    # On the baseline run include every predicate that uses this file.
    # With a single edit we can drop unrelated predicates, but keep the
    # complete transitive closure of every caller of the changed item.
    from focus import fingerprints
    original=json.loads(os.environ.get('COL_FINGERPRINTS','{}'))
    changed={k for k,v in fingerprints(file).items() if original.get(k)!=v}
    full=src+test
    check_names(full)
    decls=list(re.finditer(pat,full,re.M))
    blocks={m[1]:full[m.start():decls[i+1].start() if i+1<len(decls) else None] for i,m in enumerate(decls)}
    deps={k:set(re.findall(r'\b\w+\b',v))&blocks.keys() for k,v in blocks.items()}
    def closure(k):
        pending={k}
        seen=set()
        while pending:
            key=pending.pop()
            seen.add(key)
            pending.update(deps[key]-seen)
        return seen
    if len(changed)==1 and any(k.startswith('test_col_') and closure(k)&changed for k in blocks):
        items=changed
    # A closed upper bound can spin forever on spare backing slots.
    # Exercise a minimal empty index before running the longer traces.
    if 'col_stamp_seek' in items:
        empty=closure('test_col_empty_stamps')
        compare('\n'.join(v for k,v in blocks.items() if k in empty))
    used=set()
    for k in blocks:
        if k.startswith('test_col_') and (calls:=closure(k))&items:
            used.update(calls)
    assert used,items
    compare('\n'.join(v for k,v in blocks.items() if k in used))
