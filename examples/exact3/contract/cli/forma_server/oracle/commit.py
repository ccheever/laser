"""Ordered commit decisions including failures before and after the journal."""
import json,shutil,random
import group_runner as g
from traces import canonical
from wire import literal

def generate(seen):
    w=g.work
    src=(g.rust/'contract/cli/src/forma_serve.rs').read_text()
    body=src[src.index('    fn commit(\n'):src.index('    /// Stop serving')]+src[src.index('    fn complete_or_exit('):]
    body=body.replace('std::fs::','host::').replace('self.stop(','stop!(')
    body=body.replace('std::env::var_os("EXACT_FORMA_CRASH_AFTER_RENAME").is_some()', 'IO.with(|x|x.borrow().crash)')
    body=body.replace('std::process::exit(9);','return Err(json!({"crash":true}));')
    (w/'commit_body.rs').write_text('impl Server{\n'+body)
    shutil.copyfile(g.oracle/'commit.rs',w/'commit.rs')
    g.rustc('commit','commit-ref',deps=('serde_json',))
    rows=[(n,m,start,crash,[]) for n,m,start in [(0,0,0),(0,1,1),(1,0,0),(1,1,1),(3,3,2),(4,6,9),(1,2,99)] for crash in (True,False)]
    def add(*faults,n=3,m=4):
        rows.append((n,m,501,False,list(faults)))
    for op in range(1,17):
        add((op,0,-1))
    add((2,0,1))
    add((16,0,-1),(17,0,-1))
    for op in (3,4,5):
        for i in (0,1,2):add((op,i,-1),(22,i,-1),(25,0,-1))
    for op in (7,8,9,10):
        for state in (-1,0,1):add((op,0,-1),(24,0,state))
    for op in (13,14,15):
        add((op,0,-1),(18,0,-1))
        for state in (-1,0,2):add((op,0,-1),(19,1,state))
    for result in (-1,0,2):
        add((12,2,result))
        add((12,1,result),(27,0,-1))
        for op in (20,21):add((12,0,result),(op,0,-1))
    add((12,0,0),n=0)
    add((6,0,-1),n=0)
    add((7,0,-1),n=0)
    add((14,0,-1),n=0)
    rng=random.Random(4340)
    for i in range(44):
        n=rng.randrange(1,9)
        op=rng.choice([3,4,5,12,13])
        add((op,rng.randrange(n),-1),n=n,m=n)
    (w/'commit.ndjson').write_text(''.join(canonical(r)+'\n' for r in rows))
    lines=g.run(2,'reference_commit',['./commit-ref']).splitlines()
    out=[(g.oracle/'commit.in').read_text()]
    for i,((n,m,start,crash,_),line) in enumerate(zip(rows,lines,strict=True)):
        trace,end,code=json.loads(line)
        encoded=bytes(v for op,idx,result in trace for v in [op,idx,result+1])
        out.append(f'\npub fn test_cli_commit_{i}() -> bool:\n\tfacets no_gc, fuel\n')
        out.append(f'\treturn cli_commit_check(files: {n},expected: {m},start: {start},crash: {str(crash).lower()},trace: {literal(encoded)},end: {end},code: {code})\n')
    (w/'commit_test.lsrk').write_text(''.join(out))
