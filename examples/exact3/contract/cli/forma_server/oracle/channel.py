"""Cross-check response identifiers and client and write options."""
import json,shutil
import group_runner as g
from traces import canonical
from wire import literal

def generate(seen):
    rows=[canonical(r['request']) for r in seen if 'request' in r]
    rows+=['{}','{"id":12,"ix":34,"idfirst":42}','{"idmore":8}','{"aa":24}','{"id":null}','{"id":0,"id":[{"k":true},null,1,{},[2]]}',
           r'{"\u0069d": { "z":true, "a": [] }}','{"id":-3,"client":3}',
           '{"method":"hello","id":[true],"client":null,"keep":false}',
           '{"id":"it","client":"ok","texts":true,"restore":true,"keep":true}',
           '{"method":"undo","texts":true,"restore":false,"id":2.25}',
           '{"method":"transaction","texts":true,"client":[],"keep":1}',
           '{"a":{"id":"a"},"id":{"id":"kept"},"b":{"id":false}}']
    w=g.work
    (w/'channel.ndjson').write_text(''.join(s+'\n' for s in rows))
    shutil.copyfile(g.oracle/'channel.rs',w/'channel.rs')
    g.rustc('channel','channel-ref',deps=('serde_json',))
    results=g.run(2,'reference_channel',['./channel-ref']).splitlines()
    out=[(g.oracle/'channel.in').read_text()]
    for i,(s,line) in enumerate(zip(rows,results,strict=True)):
        ident,*flags=json.loads(line)
        args=','.join(f'{key}: {canonical(value)}' for key,value in zip(('write','keep','restore','texts','invalid','client'),flags,strict=True))
        out.append(f'\npub fn test_cli_channel_{i}() -> bool:\n\tfacets no_gc, fuel\n')
        out.append(f'\treturn cli_channel_case(s: {literal(s.encode())},id: {literal(ident.encode())},{args})\n')
    (w/'channel_test.lsrk').write_text(''.join(out))
