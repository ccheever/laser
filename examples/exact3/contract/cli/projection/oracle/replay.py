import json,struct
from pathlib import Path

def literal(raw):
    return 'b"'+''.join('\\x%02x'%b for b in raw)+'"'

def words(items,kind='I'):
    return struct.pack('<'+str(len(items))+kind,*items)

def cases(work):
    yield Path('oracle/replay.lsrk').read_text()
    for i,line in enumerate((work/'json.tsv').read_text().splitlines()):
        t,a,b,e,r,c,w,f=line.split('\t')
        yield f'''
pub fn test_cli_projection_json_{i}() -> bool:
	return cli_projection_json_case(t: {t}, a: {a}, bytes: {literal(bytes(json.loads(b)))}, edges: {literal(words(json.loads(e)))}, rows: {literal(words(json.loads(r)))}, cells: {literal(words(json.loads(c),'Q'))}, want: {literal(w.encode())}, full: {literal(f.encode())})
'''
    for i,line in enumerate((work/'plans.tsv').read_text().splitlines()):
        p,b,w,v=map(json.loads,line.split('\t'))
        result=bytearray()
        at=0
        while at<len(v):
            result.extend(words(v[at:at+4]))
            n=v[at+3]
            at+=4
            result.extend(v[at:at+n])
            at+=n
        yield f'''
pub fn test_cli_projection_plan_{i}() -> bool:
	return cli_projection_plan_case(raw: {literal(words(p))}, bytes: {literal(bytes(b))}, want: {literal(words(w))}, results: {literal(result)})
'''
    for i,line in enumerate((work/'aliases.tsv').read_text().splitlines()):
        p,b,call,off,n,arm,w=map(json.loads,line.split('\t'))
        want=words(w[:2])+bytes(w[2:])
        yield f'''
pub fn test_cli_projection_alias_{i}() -> bool:
	return cli_projection_alias_case(raw: {literal(words(p))}, bytes: {literal(bytes(b))}, call: {call}, off: {off}, n: {n}, arm: {arm}, want: {literal(want)})
'''
