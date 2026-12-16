"""Replay the captured exchanges independently of the live adapter."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
from join import join
from requests import literal

def lit(data):
    return literal(data.encode().hex())

def fixture_tests():
    cases=[]
    kinds=['text/plain','text/html; charset=utf-8','application/json']
    for i,line in enumerate(Path('oracle/http.jsonl').read_text().splitlines()):
        eof,raw,reply=json.loads(line)
        code=int(reply.split(' ')[1])
        header,body=reply.split('\r\n\r\n',1)
        steps=[f'pub fn test_fixture_{i}() -> bool:', 'facets no_gc, fuel',
               'var dst:FixedArray[u8,768]=fixed_new()']
        if code==503:
            steps+=['if ss_slot(current:64,acquire:true)!=64: return false',
                    f'return ss_busy(edit dst:dst.as_mut_slice())=={len(reply)} and dst.as_slice().eq_at(0,{lit(reply)})']
        else:
            content=header.split('\r\n')[1].split(': ')[1]
            head=header+'\r\n\r\n'
            kind=kinds.index(content)
            steps+=['var meta:FixedArray[u32,6]=fixed_new()',f'let raw={lit(raw)}',
                    f'let token={lit("a"*64)}',
                    f'let result=ss_request(raw:,token:,port:4740,eof:{str(eof).lower()},edit meta:meta.as_mut_slice(),edit dst:dst.as_mut_slice())']
            if body=='path must start with /' or code in (200,404):
                action=400 if code==400 else 3 if raw.startswith('POST') else 1
                steps+=['if result!=0: return false',
                        'let path=raw.tail(meta[1]).take(meta[2])',
                        f'if ss_route(method:raw.take(meta[0]),path:)!={action}: return false']
                if code==200 and action==1:
                    page='<!doctype html><html><head></head><body>ok</body></html>'
                    steps += [f'if ss_html(page:{lit(page)},token:,edit dst:dst.as_mut_slice())!={len(body)} or not dst.as_slice().eq_at(0,{lit(body)}): return false']
                if code==200 and action==3:
                    payload=body[len('{"accepted":true,"refused":null,"said":'):-1]
                    steps += [f'if ss_outcome(ok:true,payload:{lit(payload)},edit dst:dst.as_mut_slice())!={len(body)} or not dst.as_slice().eq_at(0,{lit(body)}): return false']
            else:
                steps += [f'if result!={code} or meta[5]!={len(body)} or not dst.as_slice().eq_at(0,{lit(body)}): return false']
            steps += [f'return ss_head(status:{code},kind:{kind},size:{len(body.encode())},launches:0,ticks:0,edit dst:dst.as_mut_slice())=={len(head)} and dst.as_slice().eq_at(0,{lit(head)})']
        cases.append('\n\t'.join(steps)+'\n')
    return cases

def verify(root,report,run):
    raw=join()
    assert hashlib.sha256(raw.encode()).hexdigest()==report['source_sha256']
    tests=fixture_tests()
    file=root/'fixtures.lsrk'
    file.write_text(raw+'\n'+'\n'.join(tests))
    result=json.loads(run(os.environ['LASER'],'test',file,'--json','--native-timeout-ms','3600000'))
    assert result['ok'] and result['passed']==len(tests)>0
    assert [(e['path'],e['status']) for e in result['entries']]==[(str(file),'complete')]
    assert set(result['arms'])=={'native-o3','native-asan-ubsan','pilot'}
    report['fixture_replay']=dict(tests=result['passed'],arms=result['arms'])
    for name,field in [('http.jsonl','fixture_replies'),('transport.tsv','transport')]:
        data=(Path('oracle')/name).read_bytes()
        assert hashlib.sha256(data).hexdigest()==report['integration'][field]['sha256'], name
