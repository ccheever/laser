"""Private journal decoder over the wire tests' records and malformed inputs."""
import json,shutil,random
import group_runner as g
from traces import canonical
from wire import literal

def generate(seen):
    w=g.work
    src=g.rust/'contract/cli/src'
    data=(src/'forma_serve.rs').read_text()
    decl=data[data.index('struct Rename {'):data.index('struct Server {')]
    journal=data[data.index('    fn journal('):data.index('    /// Remove temporary files')]
    (w/'renames.rs').write_text(decl+'impl Server{\n'+journal+'}\n')
    data=(src/'forma_answers.rs').read_text()
    start=data.index('fn temp_name(')
    (w/'temp_name.rs').write_text(data[start:data.index('\n}',start)+2])
    shutil.copyfile(g.oracle/'journal.rs',w/'journal.rs')
    g.rustc('journal','journal-ref',deps=('serde_json',))
    rows=[bytes(r['data']).decode() for r in seen if r.get('path','').endswith('/forma.journal')]
    rows+=['{}','[]','[','3','{','{"renames": [','bad','{"renames":false}','{"renames":[null]}']
    record={'tmp':'forma-0-A.tmp','file':'app.forma','digest':'the-new','before':'the-old'}
    def add(*items):rows.append(canonical({'renames':list(items)}))
    add()
    add(record)
    add(record,dict(record,file='brand.forma'))
    add(record,dict(record,file='lib/main.contract',digest='💚',before=''))
    for k in record:
        add({a:b for a,b in record.items() if a!=k})
        for v in (None,False,[],{},7,''):
            add(record,{**record,k:v})
    rng=random.Random(8781)
    for i in range(25):
        name='forma-'+''.join(rng.choices('az0-2B../',k=i))+'.tmp'
        add(dict(record,tmp=name))
    for f in ('../app.forma','main.contract','app.forma/','app.forma\0','app','app.forma\0brand.forma'):
        add(dict(record,file=f))
    (w/'journal.ndjson').write_text(''.join(canonical(r)+'\n' for r in rows))
    lines=g.run(2,'reference_journal',['./journal-ref']).splitlines()
    out=[(g.oracle/'journal.in').read_text()]
    for i,(s,line) in enumerate(zip(rows,lines,strict=True)):
        result=json.loads(line)
        if 'error' in result:
            expect=result['error'].encode()
            n=-10-len(expect)
        else:
            n=4*len(result['rows'])
            expect=b''.join(bytes([len(c.encode())])+c.encode() for r in result['rows'] for c in r)
        out.append(f'\npub fn test_cli_journal_{i}() -> bool:\n\tfacets no_gc, fuel\n')
        out.append(f'\treturn cli_journal_check(s: {literal(s.encode())},expect: {literal(expect)},result: {n})\n')
    (w/'journal_test.lsrk').write_text(''.join(out))
