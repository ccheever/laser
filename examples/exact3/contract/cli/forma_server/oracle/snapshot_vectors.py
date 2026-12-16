"""Observe the Rust transaction and undo filters and snapshot ordering."""
import json,shutil,random,itertools
import group_runner as g
from traces import canonical
from wire import literal

def generate(seen):
    w=g.work
    src=(g.rust/'contract/cli/src/forma_serve.rs').read_text()
    def stale(name):
        start=src.index('let stale: Vec<&String>',src.index('    fn '+name+'('))
        return src[start:src.index('        if !stale.is_empty()',start)]
    files=src[src.index('    fn files('):src.index('        let owned = self.walk().owned.clone()')].replace('fn files(', 'fn others(')
    read=src[src.index('    fn read_files('):src.index('    /// Each design file there now')]
    digest=src[src.index('pub fn digest('):src.index('/// An inverse')]
    body=digest+'''fn stale<'a>(snap:&'a Snapshot,write:bool,ops:&[(String,())],contract_ops:&[(String,())],seen:&BTreeMap<String,String>,requires:&'a BTreeMap<String,String>)->Vec<&'a String>{
'''+stale('transaction')+'''stale}
fn undo<'a>(snap:&Snapshot,issued:&'a Issued)->Vec<&'a String>{
'''+stale('undo')+'''stale}
impl Server{
    fn files(&self)->Result<Vec<String>,String>{Ok(vec![self.design.clone()])}
'''+files+'''Ok(others)}
'''+read+'}\n'
    (w/'snapshot_body.rs').write_text(body)
    shutil.copyfile(g.oracle/'snapshot.rs',w/'snapshot.rs')
    g.rustc('snapshot','snapshot-ref',deps=('serde_json','sha2'))
    rng=random.Random(22241)
    rows=[]
    for i in range(90):
        def keys():return rng.sample(range(8),rng.randrange(8))
        def pairs(index):return [element for k in index for element in (k,rng.randrange(3))]
        rows.append(['stale',[i%2==0,pairs(keys()),keys(),keys(),pairs(sorted(keys())),pairs(sorted(keys())),pairs(keys())]])
    for flags in itertools.product((False,True),repeat=4):
        write,f,c,s=flags
        rows.append(['stale',[write,[0,1],[0] if f else [],[0] if c else [],[0,1] if s else [],[0,0],[0,2]]])
    rows+=[['file',[n,list(content)],flag] for n in range(4) for flag in (True,False) for content in [b'',b'\xff',b'valid']]
    payloads={bytes(r['data']) for r in seen if 'data' in r}
    payloads.update(r['design'].encode() for r in seen if 'design' in r)
    rows.extend(['file',[1,list(s)],False] for s in sorted(payloads))
    entries=[b'z.forma',b'aa.forma',b'.forma',b'app.forma',b'b.forma',b'app.contract',b'c.forma',b'k.forma\xff',b'\xff.forma',b'x',b'dir.forma']
    directory=w/'siblings'
    directory.mkdir(exist_ok=True)
    for name in entries:
        child=directory/name.decode(errors='surrogateescape')
        if name==b'dir.forma':child.mkdir(exist_ok=True)
        else:child.write_bytes(b'')
    rows.append(['dir',None])
    (w/'snapshot.ndjson').write_text(''.join(canonical(r)+'\n' for r in rows))
    lines=g.run(2,'reference_snapshot',['./snapshot-ref']).splitlines()
    out=[(g.oracle/'snapshot.in').read_text()]
    for i,(r,line) in enumerate(zip(rows,lines,strict=True)):
        result=json.loads(line)
        if r[0]=='stale':
            write,*lists=r[1]
            data=bytes(map(len,lists))+bytes(sum(lists,[]))
            test=f'cli_stale_check(data: {literal(data)},expect: {literal(bytes(result[0]))},inverse: {literal(bytes(result[1]))},write: {str(write).lower()})'
        elif r[0]=='file':
            code,digest=result
            presence,s=r[1]
            test=f'cli_snapshot_check(presence: {presence},absent: {str(r[2]).lower()},s: {literal(s)},digest: {literal(digest.encode())},expect: {code})'
        else:
            flags=bytes(int(p!=b'dir.forma') for p in entries)
            offsets=[]
            at=0
            for p in entries:
                offsets.extend([at,at+len(p)])
                at+=len(p)
            order=bytes(entries.index(p.encode()) for p in result)
            test=f'cli_siblings_check(names: {literal(b"".join(entries))},flags: {literal(flags)},offsets: {literal(bytes(offsets))},want: {literal(order)})'
        out.append(f'\npub fn test_cli_snapshot_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn {test}\n')
    (w/'snapshot_test.lsrk').write_text(''.join(out))
