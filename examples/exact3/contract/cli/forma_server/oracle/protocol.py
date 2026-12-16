"""Use the unmodified handle dispatcher with method boundary observers."""
import json,shutil,random
import group_runner as g
from traces import canonical
from wire import literal

def generate(seen):
    w=g.work
    src=g.rust/'contract/cli/src'
    data=(src/'forma_serve.rs').read_text()
    handle=data[data.index('    fn handle('):data.index('    fn hello(')]
    (w/'handle.rs').write_text('impl Server{\n'+handle+'}\n')
    data=(src/'forma_import.rs').read_text()
    start=data.index('pub(crate) fn marks_only(')
    (w/'marks.rs').write_text(data[start:data.index('\n}',start)+2])
    shutil.copyfile(g.oracle/'protocol.rs',w/'protocol.rs')
    g.rustc('protocol','protocol-ref',deps=('serde_json',))
    rows=[canonical(r['request']) for r in seen if 'request' in r]
    rows+=['{}','[]','[','3','{','{"a":','bad','{"key":"\\x"}','[1,]',canonical({'method':False}),
           '{"method":"a","method":"uses","id":[]}','{"method":"resol\\u0076e","tokens":null}',
           '{"method":"hello","id":null,"paths":true}','{"id":true,"method":"hello","paths":false}',
           '{"method":"hello","id":"client","paths":1}','{"method":null,"id":{"u":3}}']
    for k in ('marks','source','sources','baseline'):
        for v in (None,False,[],{},7,''):
            rows.append(canonical({'method':'import-plan','marks':[],k:v}))
    rng=random.Random(8781)
    for i in range(25):
        rows.append(canonical({'method':'x'*rng.randrange(10),'id':rng.choice([None,1,{},False,'a'])}))
    for n in (128,129):rows.append(canonical({'method':'x'*n}))
    (w/'protocol.ndjson').write_text(''.join(canonical(r)+'\n' for r in rows))
    lines=g.run(2,'reference_protocol',['./protocol-ref']).splitlines()
    out=[(g.oracle/'protocol.in').read_text()]
    for i,(s,line) in enumerate(zip(rows,lines,strict=True)):
        action,tag,present,ok,paths,message=json.loads(line)
        args=f'present: {present},ok: {ok},paths: {paths}'.lower()
        out.append(f'\npub fn test_cli_protocol_{i}() -> bool:\n\tfacets no_gc, fuel\n')
        out.append(f'\treturn cli_protocol_check(s: {literal(s.encode())},msg: {literal(message.encode())},action: {action},tag: {tag},{args})\n')
    (w/'protocol_test.lsrk').write_text(''.join(out))
