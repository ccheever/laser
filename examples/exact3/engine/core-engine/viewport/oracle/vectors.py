import json,struct
from pathlib import Path as P

def literal(words):
    return 'b"'+''.join('\\x%02x'%x for x in struct.pack('<%dI'%len(words),*words))+'"'

def traces():
    result=P("oracle/replay.lsrk").read_text()+"".join(p.read_text() for p in sorted(P("oracle").glob("*_test.lsrk")))
    for i,line in enumerate(P('oracle/capture.tsv').read_text().splitlines()):
        name,op,source,old,code,new,before,after=line.split('\t')
        s=json.loads(source)
        if op=='0': boxed=False
        tracked=name.startswith(('preferences::','text_size::'))
        # The oversized text fixture always reports a solver failure.
        error=2 if op!='0' and name.startswith('text_size::a_refused') else 0
        args=dict(op=op,input=literal(s),old=literal(json.loads(old)),expected=literal(json.loads(new)),
                  before=before,after=after,expected_code=code,error=error,
                  boxed=str(boxed).lower(),tracked=str(tracked).lower())
        result+=f'\n@export_abi\npub fn test_ce_viewport_trace_{i}() -> bool:\n\treturn ce_viewport_test_trace('+','.join(f'{k}:{v}' for k,v in args.items())+')\n'
        if op=='1' and not error:
            boxed=boxed or any(s[j] for j in [0,3,4,5,6,14])
    return result

def observations(target=None):
    chunks=[]
    for i,line in enumerate(P('oracle/observations.tsv').read_text().splitlines()):
        kind,*v=line.split('\t')
        if kind=='poll':
            group='effects'
            check='ce_viewport_poll_trace(present:{},answers:{},trace:{},ready:{})'.format(*v)
        elif kind=='policy':
            group='scroll'
            check='ce_keyboard_policy(b"{0}")=={1} and ce_viewport_dismissal(b"{0}")=={2}'.format(*v)
        elif kind=='white':
            group='measure'
            check='ce_field_white_space(field:{},authored:{})=={}'.format(*v)
        else:
            assert kind=='hyphen'
            group='measure'
            check='ce_paragraph_hyphens({})=={}'.format(*v)
        if target is None or group==target or (target=='host' and group=='effects'):
            chunks.append(check)
    return ''.join(f'\n@export_abi\npub fn test_ce_viewport_observation_{i}() -> bool:\n'+
                   ''.join(f'\tif not ({c}): return false\n' for c in chunks[i:i+10])+'\treturn true\n'
                   for i in range(0,len(chunks),10))
