"""Generate ordered request and error traces from the private Rust recovery."""
import json,shutil,random,itertools
import group_runner as g
from traces import canonical
from wire import literal

def generate(seen):
    w=g.work
    data=(g.rust/'contract/cli/src/forma_serve.rs').read_text()
    recover=data[data.index('    fn recover('):data.index("    /// A journal's renames")]
    assert recover.count('std::fs::')==3
    (w/'recover.rs').write_text('impl Server{\n'+recover.replace('std::fs::','host::')+'}\n')
    shutil.copyfile(g.oracle/'recovery.rs',w/'recovery.rs')
    g.rustc('recovery','recover-ref',deps=('serde_json',))
    rows=[([],99),([],0)]
    rows+=[([2,1],i) for i in range(1,10)]
    rows+=[(p,0) for p in itertools.product(range(4),repeat=2)]
    valid=[(0,2),(2,0),(2,1),(2,2),(2,3)]
    rows+=[(p+q,0) for p,q in itertools.product(valid,repeat=2)]
    rng=random.Random(22241)
    for _ in range(54):
        cases=[rng.choice(valid) for i in range(rng.randrange(1,9))]
        rows.append((sum(cases,()),0))
    (w/'recover.ndjson').write_text(''.join(canonical(r)+'\n' for r in rows))
    lines=g.run(2,'reference_recovery',['./recover-ref']).splitlines()
    out=[(g.oracle/'recovery.in').read_text()]
    for i,(_,line) in enumerate(zip(rows,lines,strict=True)):
        trace,failure=json.loads(line)
        encoded=bytes(v for op,idx,result,d in trace for v in [op,idx,result+1,d])
        out.append(f'\npub fn test_cli_recover_{i}() -> bool:\n\tfacets no_gc, fuel\n')
        out.append(f'\treturn cli_recovery_check(trace: {literal(encoded)},failure: {failure})\n')
    (w/'recovery_test.lsrk').write_text(''.join(out))
