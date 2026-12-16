"""Check the exact serialized journal and sorted parent list."""
import json,shutil,random,struct
import group_runner as g
from traces import canonical
from wire import literal

def generate(seen):
    w=g.work
    src=(g.rust/'contract/cli/src/forma_serve.rs').read_text()
    decl=src[src.index('struct Rename {'):src.index('struct Server {')]
    record=src[src.index('        let record = json!({"renames"'):src.index('        let staged = state.join')]
    parents=src[src.index('        let mut dirs: Vec<PathBuf>'):src.index('        for d in dirs {')]
    body=decl+'''fn record(renames:&[Rename])->Value{
'''+record+'''record}
fn parents<'a>(files:impl Iterator<Item=&'a str>)->Vec<PathBuf>{
'''+parents.replace('self.dir.join(f)','PathBuf::from(f)')+'dirs}\n'
    (w/'record.rs').write_text(body)
    shutil.copyfile(g.oracle/'publication.rs',w/'publication.rs')
    g.rustc('publication','publication-ref',deps=('serde_json',))
    rng=random.Random(22241)
    paths=['app.forma','brand.forma','aa/b/c','a.a/b','a/c','a/b/d','a/b/c','é/a/b','é/a','a/b.b/child','a/b/child/file','"x"/\\','tab\t/\n']
    rows=[]
    for i in range(45):
        rows.append([[f'forma-0-{j}.tmp',s,'new','old'] for j,s in enumerate(rng.sample(paths,rng.randrange(len(paths)+1)))])
    rows+=[[],[['forma-a-b.tmp','app.forma','a'*64,'b'*64]]]
    (w/'publication.ndjson').write_text(''.join(canonical(r)+'\n' for r in rows))
    lines=g.run(2,'reference_publication',['./publication-ref']).splitlines()
    out=[(g.oracle/'publication.in').read_text()]
    for i,(items,line) in enumerate(zip(rows,lines,strict=True)):
        text,names=json.loads(line)
        offsets=[]
        data=bytearray()
        for row in items:
            offsets.append(len(data))
            for field in row:
                data.extend(field.encode())
                offsets.append(len(data))
        encoded=b''.join(struct.pack('<H',k) for k in offsets)
        parents=b''.join(bytes([len(s.encode())])+s.encode() for s in names)
        out.append(f'\npub fn test_cli_record_{i}() -> bool:\n\tfacets no_gc, fuel\n')
        out.append(f'\treturn cli_record_check(data: {literal(data)},offsets: {literal(encoded)},encoded: {literal(text.encode())},parents: {literal(parents)})\n')
    (w/'publication_test.lsrk').write_text(''.join(out))
