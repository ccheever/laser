"""Reassemble compound answers from the original field loans. Keep the
child provider's body opaque for methods implemented by the view, edit
and watch groups. Compare line endings and the changed event as well."""
import group_runner as g
from traces import canonical
from wire import literal

keys=('before','changed','class','client','diff','files','inverse','synthetic','texts','written','aliases','plan','sites','token','baseline','digest','text')
actions=('','hello','describe','resolve','explain','uses','propose','scrub-fold','transaction','undo','compare','revert-plan','import-plan','export')

def generate(seen):
    rows=[r for r in seen if 'request' in r and r['reply']!=None]
    out=[(g.oracle/'reply.in').read_text()]
    for i,r in enumerate(rows):
        req,reply=r['request'],r['reply']
        op=actions.index(req['method'])
        error='error' in reply
        answer=reply['error' if error else 'ok']
        assert req['id']==reply['id']
        ident=canonical(req['id']).encode()
        parts=[b'']*18
        if error or op not in (1,5,6,8,9,13):
            parts[-1]=canonical(answer).encode()
        else:
            for j,k in enumerate(keys):
                if k in answer:parts[j]=canonical(answer[k]).encode()
        data=b''.join(p+b'\0' for p in parts)
        expected=''.join(canonical(v)+'\n' for v in [reply,*r['events']]).encode()
        out.append(f'\npub fn test_cli_reply_{i}() -> bool:\n\tfacets no_gc, fuel\n')
        out.append(f'\treturn cli_reply_check(op: {op},failed: {str(error).lower()},id: {literal(ident)},data: {literal(data)},expected: {literal(expected)})\n')
    (g.work/'reply_test.lsrk').write_text(''.join(out))

def wasm():
    # The largest recorded export is more than 130 KiB. Explicit
    # stack sizing in the pinned compiler requires a single source.
    # Join exactly these modules, removing only the local imports.
    import re
    bodies=[]
    imports=[]
    for m in ['fields','cursor','reply','reply_test']:
        for line in (g.work/(m+'.lsrk')).read_text().splitlines():
            if line.startswith('from '):imports.append(line.split('"')[1])
            else:bodies.append(line)
    assert imports==['fields.lsrk','cursor.lsrk','reply.lsrk']
    names=[re.fullmatch(r'pub fn (test_cli_\w+)\(\) -> bool:',line)[1] for line in bodies if line.startswith('pub fn test_')]
    assert names and len(names)==len(set(names))
    (g.work/'reply_wasm.lsrk').write_text('\n'.join(bodies)+'\n')
    flags=[a for test in names for a in ('--wasm-export','laser_'+test)]
    g.run(1,'build_reply_wasm',[g.laser,'build','reply_wasm.lsrk','--release','--lean','--target=wasm32',
          *flags,'--wasm-ld-arg=-zstack-size=524288','-o','reply_wasm.wasm'])
    output=g.run(2,'wasm_reply_wasm',['node',g.repo.parent/'shared/oracle/wasm.js','reply_wasm.wasm',*names])
    assert output.splitlines()==names
    g.evidence['rungs']['2'][-1].update(passed=len(names),tests=len(names),target='wasm32')
