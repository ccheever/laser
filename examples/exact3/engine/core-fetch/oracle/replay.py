from fixtures import verify
from harvest import *
def blob(x):
    return 'b"'+''.join(chr(c) if 32<=c<127 and c not in (34,92) else f'\\x{c:02x}' for c in x)+'"'
def checks(m):
    extra=m['extra'] or {}
    nodes,size=extra.get('budget',[0,0])
    pairs={} if extra.get('listed') else dict(enumerate(m['counts']))
    if 'asked' in extra:
        pairs[24]=int(extra['asked'])
        for idx,key in enumerate(['places','runs']):
            values=extra[key]
            pairs[25+idx]=0xffffffff if values is None else len(values)
            for i,x in enumerate(values or []):
                pairs[27+2*i+idx]=x
    if extra.get('cursor') and extra.get('next'):
        for i,x in enumerate(extra['next'][0].encode()):
            pairs[1000000+i]=x
    tags=['missing','number','boolean','string','null','','array','object','string over 4096 bytes','invalid pointer']
    why=m['failure']
    if why:
        pairs.update({8:why[0],9:0xffffffff if why[1]==None else why[1],10:tags.index(why[2]),11:tags.index(why[3])})
    if 'budget' in extra:
        left=extra['left']
        if left.startswith('Ok'):
            a,b=map(int,re.findall('[0-9]+',left))
            pairs.update({7:int('not JSON' in (extra['message'] or '')),13:a,14:b})
        elif 'Aggregate' in left:pairs[7]=3
        else:pairs.update({7:4,12:int(re.search('[0-9]+',left)[0])})
        pairs[2000000+int(extra['report'])]=1 if 'Aggregate' in left else 0 if extra['message'] is None else 2 if not extra['report'] else 3 if 'List' in left else 5
    if 'link' in extra:
        err=extra.get('error','' if 'next' in extra else 'Rows')
        pairs[2000002+int(bool(extra['cursor']))]=1 if err.startswith('CursorShape') else 2 if err.startswith('Rows') else 3 if not extra['cursor'] else 4 if extra.get('next') else 0
    if extra.get('cursor'):
        if 'error' in extra and extra['error'].startswith('CursorShape'):
            pairs[17]=tags.index(extra['error'].split('"')[-2])
        elif 'next' in extra:
            pairs[17]=0
            pairs[16]=len(extra['next'][0].encode()) if extra['next'] else 0
    return struct.pack('<II',nodes,size)+b''.join(struct.pack('<II',i,x) for i,x in pairs.items())
def make():
    seen=set()
    tests=[]
    index=[]
    with (work/'packed.bin').open('wb') as out:
        for i,(case,m,s,w,b,e) in enumerate(cases()):
            c=checks(m)
            parts=(s,w,b,e,c)
            digest=hashlib.sha256()
            for p in parts:
                n=struct.pack('<I',len(p))
                out.write(n);out.write(p)
                digest.update(n);digest.update(p)
            h=digest.hexdigest()
            small=len(s)<=480 and len(w)<=1200 and len(b)<=600
            pilot=small and h not in seen
            index.append(dict(id=i,case=case,bytes=len(s),digest=h,three_arm=pilot,**m))
            if pilot:
                seen.add(h)
                args=', '.join(f'{name}: {blob(x)}' for name,x in zip(['s','words','text','expected','checks'],parts))
                cap=5000 if len(s)>150 or len(b)>100 else 512
                tests.append(f'''\n@export_abi
pub fn test_fetch_vector_{i}() -> bool:
\tvar w: FixedArray[u32,{cap}]=fixed_new()
\tvar b: FixedArray[u8,1024]=fixed_new()
\treturn fetch_replay({args}, edit w: w.as_mut_slice(), edit b: b.as_mut_slice())==0
''')
    verify('oracle/vectors.jsonl',''.join(json.dumps(x,separators=(',',':'))+'\n' for x in index))
    return ''.join(tests),len(index),len(tests)
if __name__=='__main__':
    from join import joined
    tests,n,k=make()
    src=joined()+Path('oracle/replay.lsrk').read_text()
    (work/'three.lsrk').write_text(src+tests)
    (work/'replay.lsrk').write_text(src)
    print(n,k)
