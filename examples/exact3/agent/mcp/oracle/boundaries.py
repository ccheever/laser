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
    return more+case.replace('test_mcp_0()', 'test_mcp_exact_query_page()')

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
