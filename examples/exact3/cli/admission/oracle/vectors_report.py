"""Replay each K decision against the exact Rust report projection."""
import json
from replay import lit
from vectors_fmt import words,string
from vectors_module import compact

def cases(oracle):
    ids=['check.finding','lower-termination-bound','check.warning','analyze-read-after-assign',
         'lower-control-unnamed','lower-control-image-unnamed','lower-press-not-control']
    hosts=[None,'web','ios','macos','android','preview','','other']
    for kind,data,(value,text,findings,_,_) in map(json.loads,(oracle/'reports.jsonl').read_text().splitlines()):
        if kind=='issue':
            key,msg,src,hole,info,file=data
            d,=findings
            raw=words(ids.index(d['id']))+string(d['message'])
            if hole is not None:
                obj,=value['holes']
                located={**hole,**{k:obj[k] for k in ['file','line','col','end_col']}}
                assert located==obj
                raw+=words(2)+string(d['expected'])+string(d['actual'])+string(compact(located))
            elif d['actual'] is not None:raw+=words(1)+string(d['actual'])
            else:raw+=words(0)
            r=d['range']
            if r:
                assert r['file']==file
                raw+=words(1,r['start'],r['end'],r['line'],r['column'])
            else:raw+=words(0)
            fixes=d['fixes']
            if not fixes:raw+=words(0)
            elif fixes[0]['action']['kind']=='command':
                f,=fixes
                raw+=words(1)+string(f['title'])+b''.join(map(string,f['action']['argv']))
            else:raw+=words(2)
            raw+=string(text)
            yield ['issue',key,msg,file,src or '',d['expected'] or '',compact(hole) if hole else '',*info,list(raw)]
        else:
            host,index=data
            lines=[]
            if index>=2:
                d=findings[-1]
                r=d['range']
                sub=text.split('\n',4)[-1] if index>=8 else text
                error=d['severity']=='error'
                yield ['target',value['file'],host or '',r['file'] if r else '',d['message'],bool(r),error,
                       r['line'] if r else 0,list(words(int(error))+sub.encode())]
                for item,hole in zip(findings[:-1],value['holes']):
                    lines.append(f"{hole['file']}:{hole['line']}: {item['message']}")
                lines.append(sub)
                assert '\n'.join(lines)==text
            hs=b''.join(string(compact(obj)) for obj in value['holes'])
            expected=string(compact(value))+text.encode()
            yield ['final',value['file'],host or '',list(hs),list(b''.join(map(string,lines))),
                   host is not None,value['ok'],bool(findings),value['errors'],list(expected)]
    for host,selected in zip(hosts,[0,6,2,3,4,5,0,0]):
        for ok in (True,False):
            for strict in (False,True):
                code=(1 if host is None and strict else selected) if ok else 0
                yield ['platform',host or '',host is not None,strict,ok,code]

def replay(oracle):
    names=dict(issue='id msg file src exp hole line col end warn present fixes expected',
               target='target host file msg ranged error line expected',
               final='target host holes lines present ok findings errors expected',
               platform='host present strict ok expected')
    def k(v):
        if isinstance(v,list):return lit(bytes(v))
        if isinstance(v,str):return lit(v)
        return str(v).lower()
    parts=[(oracle/'report_vectors.lsrk').read_text()]
    indices={}
    for kind,*v in cases(oracle):
        keys=names[kind].split()
        assert len(v)==len(keys)
        i=indices.get(kind,0)
        indices[kind]=i+1
        args=', '.join(key+': '+k(value) for key,value in zip(keys,v))
        parts.append(f"""pub fn test_xcli_report_{kind}_{i}() -> bool:
	facets fuel
	return xcli_r_{kind}_test({args})""")
    return '\n'.join(parts)+'\n'

def wasm(oracle,w):
    (w/'report.json').write_text(json.dumps(list(cases(oracle))))
