"""Cache identity, transfer, invalidation and refusal across requests."""
import json,shutil,random
import group_runner as g
from traces import canonical
from wire import literal

def generate(seen):
    w=g.work
    src=(g.rust/'contract/cli/src/forma_serve.rs').read_text()
    synthetic=src[src.index('    fn synthetic('):src.index('    /// Whether answers under retention')]
    synthetic=synthetic.replace('contract::retention_build','retention_build')
    log=synthetic[synthetic.index('            let line ='):synthetic.index('            let _ = file.and_then')]
    synthetic=synthetic[:synthetic.index('        if let Some(log)')]+log+'''
        PROBE.with(|v|v.borrow_mut().log=line.into());
'''+synthetic[synthetic.index('        self.kept = built.kept'):]
    under=src[src.index('    pub(super) fn known_under('):src.index('    fn state(')].replace('pub(super) fn','fn')
    (w/'retention_body.rs').write_text('impl Server{\n'+synthetic+under+'}\n')
    shutil.copyfile(g.oracle/'retention.rs',w/'retention.rs')
    g.rustc('retention','retention-ref',deps=('serde_json',))
    rng=random.Random(22241)
    rows=[[[1,1,1,1,1,1,0,0],[1,1,1,2,2,2,0,1],[1,1,0,0,0,0,0,0],[2,1,1,2,2,0,0,1],
           [1,1,1,0,0,3,1,0],[2,1,1,3,3,3,1,1],[3,2,1,0,4,0,0,0],[3,2,1,2,5,4,0,1]]]
    for i in range(55):
        rows.append([[rng.randrange(4),rng.randrange(4),rng.randrange(2),rng.randrange(4),n,
                      rng.randrange(5),rng.randrange(2),rng.randrange(2)] for n in range(1,21)])
    (w/'retention.ndjson').write_text(''.join(canonical(r)+'\n' for r in rows))
    lines=g.run(2,'reference_retention',['./retention-ref']).splitlines()
    out=[(g.oracle/'retention.in').read_text()]
    for i,(queries,line) in enumerate(zip(rows,lines,strict=True)):
        encoded=bytearray()
        for row,answer in zip(queries,json.loads(line),strict=True):
            log=answer.pop(2).encode()
            encoded.extend(bytes(row+answer+[len(log)])+log)
        out.append(f'\npub fn test_cli_retention_{i}() -> bool:\n\tfacets no_gc, fuel\n')
        out.append(f'\treturn cli_retention_check(trace: {literal(encoded)})\n')
    (w/'retention_test.lsrk').write_text(''.join(out))
