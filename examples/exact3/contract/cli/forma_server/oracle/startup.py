"""Preserve start and lock verification with a deterministic file host."""
import json,shutil,random
import group_runner as g
from traces import canonical
from wire import literal

def generate(seen):
    w=g.work
    src=(g.rust/'contract/cli/src/forma_serve.rs').read_text()
    start=src[src.index('    fn start(dir:'):src.index("    /// The app's synthetic tokens:")]
    start=start.replace('dir\n            .canonicalize()', 'canonicalise(dir)')
    start=start.replace('design\n            .canonicalize()', 'canonicalise(&design)')
    start=start.replace('contract::design_path(&dir.join("app.contract"))','(step(2,1).unwrap_or_default()>0).then(||dir.join("app.forma"))')
    start=start.replace('.filter(|p| p.is_file())','.filter(|_| step(3,2).unwrap_or_default()==2)')
    start=start[:start.index('        let started =')]+'''        let _=step(11,0);
'''+start[start.index('        let lock_id ='):]
    start=start[:start.index('            vocab:')]+start[start.index('        };\n        server.same_state()'):]
    check=src[src.index('    fn state('):src.index('    /// Complete a transaction')]
    (w/'start.rs').write_text('impl Server{\n'+(start+check).replace('std::fs::','')+'}\n')
    shutil.copyfile(g.oracle/'startup.rs',w/'startup.rs')
    g.rustc('startup','startup-ref',deps=('serde_json',))
    rows=[('/app','/app/app.forma',op,-1) for op in range(18)]
    rows+=[('/app','/app/look.design',op,value) for op in [2,3,5,13,14] for value in [0,1,2,3]]
    rows+=[('/app',path,0,0) for path in ['/a','/apps/a','/app/.exact','/app/.exactly','/app/.exac','/app/.abc/a','/app/a','/app/ç','/app/a/long/b','/file']]
    rows.append(('/','/a/b.forma',0,0))
    rng=random.Random(822)
    for i in range(25):
        name=''.join(rng.choices('az0-2B.',k=rng.randrange(1,20)))
        if name not in ('.','..'):rows.append(('/d','/d/'+name,0,0))
    (w/'start.ndjson').write_text(''.join(canonical(r)+'\n' for r in rows))
    lines=g.run(2,'reference_startup',['./startup-ref']).splitlines()
    out=[(g.oracle/'startup.in').read_text()]
    for i,((root,real,_,_),line) in enumerate(zip(rows,lines,strict=True)):
        trace,at=json.loads(line)
        encoded=bytes(v for op,r in trace for v in [op,r+1])
        out.append(f'\npub fn test_cli_startup_{i}() -> bool:\n\tfacets no_gc, fuel\n')
        out.append(f'\treturn cli_startup_check(root: {literal(root.encode())},real: {literal(real.encode())},trace: {literal(encoded)},start: {at if at!=None else -1})\n')
    (w/'startup_test.lsrk').write_text(''.join(out))
