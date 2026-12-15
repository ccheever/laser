"""Derive exact-fit cases from committed Rust answers without changing the original corpus."""
import gzip
import json
from pathlib import Path
import vectors

def cases():
    _,packets=json.loads(gzip.decompress(Path('oracle/sessions.json.gz').read_bytes()))
    # Last query page from hardening_and_reads. Its single row must fit
    # even when the caller offers exactly the serialized envelope length.
    packet,st,reply=packets[555]
    request=json.loads(packet)
    assert request[0]['params']['name']=='query'
    envelope=json.loads(reply)['result']['content'][0]['text']
    request[0]['params']['arguments']['max_bytes']=len(envelope.encode())
    packet=' '+json.dumps(request,ensure_ascii=False,separators=(',',':'))
    case=next(vectors.tests([(packet,st,reply)]))
    more=''.join(vectors.tests(invocation_cases(packets))).replace('test_mcp_', 'test_mcp_extra_invoke_')
    refusals=''.join(vectors.tests(refusal_cases())).replace('test_mcp_', 'test_mcp_refusal_')
    return controls()+refusals+more+case.replace('test_mcp_0()', 'test_mcp_exact_query_page()')

def invocation_cases(packets):
    # Distinguish the row and field quantities from each other and the
    # default request of one commit. Keep the reference envelope ordering.
    def compact(v): return json.dumps(v,ensure_ascii=False,separators=(',',':'))
    for i,key,n in [(113,'rows',2),(114,'fields',3)]:
        packet,st,reply=packets[i]
        v=json.loads(packet)
        v[1][0]['rows']=2 if i==113 else 1
        v[1][0]['fields']=3
        result=json.loads(reply)
        content=result['result']['structuredContent']
        assert content['detail']['requested']==1
        content['detail']['requested']=n
        result['result']['content'][0]['text']=compact(content)
        yield (' '+compact(v),st,compact(result))
    packet,st,_=packets[100]
    v=json.loads(packet)
    v[1]=[v[1][0]]
    v[1][0].update(v='unchanged',fields=0,rows=0,changes=[])
    content=dict(committed=False,effect='mutating',handoff_url=json.loads(packets[99][2])['result']['structuredContent']['handoff_url'],ok=True,operation='edit',
                 receipt=v[1][0]['receipt'],unchanged=True)
    reply=dict(id=3,jsonrpc='2.0',result=dict(content=[dict(text=compact(content),type='text')],
                                            isError=False,structuredContent=content))
    yield (' '+compact(v),st,compact(reply))

def controls():
    """Probe K-only state, validation and host transition boundaries."""
    def as_json(value): return json.dumps(value,sort_keys=True,separators=(',',':'),ensure_ascii=False)
    def arg(v): return vectors.literal(' '+as_json(v))
    def test(name,expr):
        return f'\npub fn test_{name}() -> bool:\n\tvar dst: FixedArray[u8,8192]=fixed_new()\n\treturn {expr}\n'
    out=[]
    def result(name, call, code):
        out.append(test(name, f'({call}>>32)=={code}'))
    def buffer(name,call,expected):
        out.append(test(name,f'mcp_bytes(n: {call}, buf: dst.as_slice(), expected: {vectors.literal(expected)})'))
    edit='edit dst: dst.as_mut_slice()'
    for i,(args,stage,tag) in enumerate([
        ([],0,2),(['dev-preflight'],0,2),(['dev-preflight','x','x'],0,2),
        (['dev-preflight','--bad'],0,2),(['manifest'],0,2),(['manifest','--bad'],0,2),
        (['manifest','x','--other'],0,2),(['manifest','x','--projection'],0,2),
        (['manifest','x','--projection','--x'],0,2),(['manifest','x'],2,12),
        (['manifest','x'],1,2),(['manifest','x'],3,20),
        *[(['manifest','x','--projection',v],3,j) for j,v in enumerate('manifest public mcp webmcp apple android'.split(),20)],
        (['manifest','x','--projection','other'],3,2)]):
        result(f'cli_choice_{i}',f'mcp_cli(s: {arg([args,"x"])}, stage: {stage}, {edit})',tag)
    messages=['error','cannot open workspace `x`: error','failed to compile `x`: error',
              'failed to derive agent manifest: error','stdio error: error',
              'failed to write output: error','failed to serialize JSON output: error']
    for i,msg in enumerate(messages):
        a=[2,10,12,15,16,18,17][i]
        call=f'mcp_process(s: b"", action: {a}, yes: false, io_error: true, path: b"x", error: b"error", {edit})'
        want=vectors.literal('exact-agent-mcp: '+msg)
        out.append(test(f'cli_failure_{i}',f'mcp_check_action(value: {call}, expected: {want}, code: {1 if i in (4,5) else 2}, buf: dst.as_slice())'))
    cfg=dict(a=None,c=None,d='user',l=[],m=dict(routes=[dict(pattern='/n/:id')]),o=[],q=[])
    buffer('registry_new',f'mcp_catalog(s: {arg([None,"user",cfg["m"]])}, section: 0, {edit})',as_json(cfg))
    for sec,key in enumerate('oqlc',1):
        value=[1,2] if sec<4 else {'active_route':'/'}
        buffer(f'registry_edit_{key}',f'mcp_catalog(s: {arg([value,cfg])}, section: {sec}, {edit})',as_json({**cfg,key:value}))
    for i,(path,params,selection,code) in enumerate([
        ('/n/a',{},[],0),('/n/',{},[],6),('/n',{},[],6),('/n/2/x',{},[],6),
        ('/n/a#b',{},[],6),('/n/a?b',{},[],6),('//n/a',{},[],6),('/n/.',{},[],6),
        ('/n/..',{},[],6),('/n/a',{'a':'x'*256},[],0),('/n/a',{'a':'x'*257},[],4),
        ('/n/a',{'':'b'},[],4),('/n/a',{'a':'\x7f'},[],4),('/n/a',{'a':''},[],0),
        ('/n/a',{},[''],4),('/n/a',{},['a']*64,0),('/n/a',{},['a']*65,3),
        ('/n/a',{str(j):'v' for j in range(32)},[],0),('/n/a',{str(j):'v' for j in range(33)},[],2),
        ('/n/a',{},['x'*256]*16,5)]):
        ctx=dict(active_route=path,query_params=params,selection=selection)
        result(f'context_{i}',f'mcp_context(s: {arg([ctx,cfg])}, epoch: 9, {edit})',code)
    for size in (4096,4097):
        ctx=dict(active_route='/n/a',query_params={},selection=['x'*240]*16+[''])
        overhead=len(as_json(dict(ctx,available=True,commit_epoch=9)))
        ctx['selection'][-1]='z'*(size-overhead)
        assert 1<=len(ctx['selection'][-1])<=256
        result(f'context_bytes_{size}',f'mcp_context(s: {arg([ctx,cfg])}, epoch: 9, {edit})',0 if size==4096 else 5)
    base=dict(name='beta',params=['id'],types=[1],reads=[7,0,7,1])
    for i,(reg,q,code) in enumerate([
        ({'name':' '},False,1),({'name':'a'},False,2),({'params':[]},False,3),
        ({'params':['\t']},False,4),({'params':['id','id'],'types':[1,1]},False,5),
        ({'route':'/n/:'},False,6),({'route':'/n/:key'},False,6),({'route':'/n/:id'},False,0),
        ({'route':'/bad'},False,6),({'reads':[]},True,7),({},True,0)]):
        catalog=dict(cfg,o=[{'name':'a'},{'name':'c'}])
        value=arg([{**base,**reg},catalog])
        result(f'register_{i}',f'mcp_register(s: {value}, query: {str(q).lower()}, {edit})',code)
    for q in [True,False]:
        key='q' if q else 'o'
        catalog={**cfg,key:[{'name':'a'},{'name':'c'}]}
        expected=as_json([{'name':'a'},{**base,'reads':[0,1,7]} if q else base,{'name':'c'}])
        buffer('register_order_'+key,f'as_u32(mcp_register(s: {arg([base,catalog])}, query: {str(q).lower()}, {edit}))',expected)
    labels=[[0,1,0,'a'],[1,1,2,'b'],[1,1,3,'c'],[1,2,2,'d'],[2,1,2,True]]
    row=[1,1,2,'new']
    buffer('label_replace',f'mcp_label(s: {arg([row,dict(cfg,l=labels)])}, {edit})',as_json([row,labels[0],*labels[2:]]))
    loc=dict(file='a',line=1,col=1,end_col=2)
    diag=dict(loc,warning=False,id='bad',message='π'*130,fixes=[],related=[],hole=None)
    first=dict(diag,warning=True,message='a'*80)
    with_holes=[dict(diag,hole={'i':i}) for i in range(2)]
    def project(d):
        v=d.copy()
        v['severity']='warning' if v.pop('warning') else 'error'
        return v
    for i,(diags,shown,truncated,margin) in enumerate([
        ([],[],True,0),([],[],False,1),
        ([diag],[dict(diag,message='π'*64)],True,0),
        ([first,dict(diag,message='b'*1400)],[first],True,250),
        (with_holes,with_holes,False,128)]):
        event=dict(file='a',ok=False,diags=diags)
        warnings=sum(d['warning'] for d in diags)
        expected=as_json(dict(diagnostics=list(map(project,shown)),errors=len(diags)-warnings,
            file='a',holes=[dict(loc,info=d['hole']) for d in diags if d['hole']],
            ok=False,total_diagnostics=len(diags),truncated=truncated,warnings=warnings))
        limit=len(expected.encode())+margin
        call=f'mcp_report(s: {arg(event)}, event: 1, limit: {limit}, buffer: true, {edit})'
        out.append(test(f'report_fit_{i}',f'mcp_check_action(value: {call}, expected: {vectors.literal(expected)}, code: 2, buf: dst.as_slice())'))
    invalid=f'mcp_process(s: b"", action: 26, yes: true, io_error: false, path: b"", error: b"", {edit})'
    result('cli_invalid_completion',invalid,2)
    ctx=dict(active_route='//n/x',query_params={},selection=[])
    call=f'mcp_context(s: {arg([ctx,cfg])}, epoch: 0, {edit})'
    msg=vectors.literal('`//n/x` must be a normalized path starting with a single `/`')
    out.append(test('context_route_error',f'mcp_check_action(value: {call}, expected: {msg}, code: 6, buf: dst.as_slice())'))
    ctx['active_route']='/n/:literal'
    result('context_colon',f'mcp_context(s: {arg([ctx,cfg])}, epoch: 0, {edit})',0)
    tape=[(3,0),(5,1),(1,0),(6,4),(7,0),(8,0),(12,0),(9,2**64-1),(10,2**64-7),(11,0x3ff8000000000000),(2,0),(5,1),(3,0),(4,0),(4,0)]
    source='aπ\n"b'
    want=as_json(dict(a=['π\n"',None,True,False,2**64-1,-7,1.5],b={}))
    for i,(events,raw,capacity,n) in enumerate([
        (tape,source,len(want.encode()),len(want.encode())),(tape,source,len(want.encode())-1,-1),
        ([(1,0),(7,0),(2,0)],'',4,-1), ([(1,0),(1,0)],'',1,-1),
        ([(6,3)],'ab',8,-2), ([(6,1)],'ab',8,-2), ([(6,2)],'ab',3,-1),
        ([(6,2**32+1)],'a',8,-2), ([(13,0)],'',8,-2), ([(7,0)],'',4,4),
        ([(1,0),(2,0)],'',1,-1), ([(1,0),(1,0),(2,0),(2,0)],'',3,-1)]):
        values=[v for pair in events for v in pair]
        code=f'\npub fn test_host_write_{i}() -> bool:\n\tvar events: FixedArray[u64,{len(values)}]=fixed_new()\n'
        code+=''.join(f'\tevents[{j}]={v}\n' for j,v in enumerate(values))
        code+=f'\tvar dst: FixedArray[u8,{capacity}]=fixed_new()\n'
        code+=f'\tlet n=mcp_encode(events: events.as_slice(), text: {vectors.literal(raw)}, {edit})\n'
        if i==0: code+=f'\tif not dst.as_slice().eq_at(0,{vectors.literal(want)}): return false\n'
        out.append(code+f'\treturn n=={n}\n')
    return ''.join(out)

def refusal_cases():
    # Each request is independent of the remaining budget. Reproduce the
    # initialized session and its empty registration lists at the same step.
    used=[0,0]
    for dev,request,reply in vectors.load(Path('oracle/refusals.jsonl')):
        cfg={} if dev else dict(a=None,c=None,d="test",l=[],m={},o=[],q=[])
        packet=' '+json.dumps([request,[],cfg],separators=(',',':'),ensure_ascii=False,sort_keys=True)
        state=[1024,64,256,1024,used[dev],0,0,0,0,1,int(dev),0]
        yield packet,state,reply
        used[dev]+=1
