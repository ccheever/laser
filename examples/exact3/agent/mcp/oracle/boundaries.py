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
    return case.replace('test_mcp_0()', 'test_mcp_exact_query_page()')
