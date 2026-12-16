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
    stream=[(g.oracle/'stream.in').read_text()]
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
        src=literal(canonical(req).encode()+bytes([10]))
        stream.append(f'\npub fn test_cli_stream_{i}() -> bool:\n\tfacets no_gc, fuel\n')
        stream.append(f'\treturn cli_stream_case(src: {src},op: {op},failed: {str(error).lower()},data: {literal(data)},expected: {literal(expected)},count: {1+len(r["events"])})\n')
    (g.work/'stream_test.lsrk').write_text(''.join(stream))
    (g.work/'reply_test.lsrk').write_text(''.join(out))

def wasm(name='reply'):
    # The largest recorded export is more than 130 KiB. Explicit
    # stack sizing in the pinned compiler requires a single source.
    # Drop local imports and align indentation across the joined files.
    import re
    bodies=[]
    imports=[]
    modules=['fields','cursor','reply']
    if name=='stream':
        modules+=['shared','text','radix','digest','number','pull','json','workspace_policy',
                  'exports','wire','protocol','channel','read','transaction']
    for m in [*modules,name+'_test']:
        for line in (g.work/(m+'.lsrk')).read_text().splitlines():
            if line.startswith('from '):imports.append(line.split('"')[1])
            else:
                spaces=len(line)-len(line.lstrip(' '))
                assert spaces%2==0
                bodies.append('\t'*(spaces//2)+line[spaces:])
    assert set(imports)=={m+'.lsrk' for m in modules}
    names=[re.fullmatch(r'pub fn (test_cli_\w+)\(\) -> bool:',line)[1] for line in bodies if line.startswith('pub fn test_')]
    assert names and len(names)==len(set(names))
    (g.work/(name+'_wasm.lsrk')).write_text('\n'.join(bodies)+'\n')
    flags=[a for test in names for a in ('--wasm-export','laser_'+test)]
    g.run(1,'build_'+name+'_wasm',[g.laser,'build',name+'_wasm.lsrk','--release','--lean','--target=wasm32',
          *flags,'--wasm-ld-arg=-zstack-size=524288','-o',name+'_wasm.wasm'])
    output=g.run(2,'wasm_'+name+'_wasm',['node',g.repo.parent/'shared/oracle/wasm.js',name+'_wasm.wasm',*names])
    assert output.splitlines()==names
    g.evidence['rungs']['2'][-1].update(passed=len(names),tests=len(names),target='wasm32')
