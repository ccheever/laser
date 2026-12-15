import json,struct
from replay import lit
from vectors_fmt import words,string

def fields(r):
    return [r[k] for k in ('start','end','line','column')]

def pair(r):
    return list(struct.pack('<4Q',*fields(r))+r['file'].encode())

def cases(oracle):
    for line in (oracle/'sites.jsonl').read_text().splitlines():
        kind,*v=json.loads(line)
        if kind=='missing':
            key,target,count,ranged,explicit,requested,hint,msg=v
            out=words(int(hint is not None))
            if hint is not None: out+=string(hint)
            yield [kind,key,target or '',target is not None,count,ranged,explicit,bool(requested),list(out+string(msg))]
        elif kind=='style':
            key,info=v
            yield [kind,key,len(key.encode())-len(info[1].encode()) if info else 0,info[0] if info else '0']
        elif kind=='duplicate':
            key,old,n,a,b,related,result=v
            yield [kind,key,old,pair(a),pair(b),n,result]
        elif kind=='finding':
            key,rows,lines,output,notes=v
            files=b''
            data=[]
            for name,r in rows:
                raw=name.encode()
                data.extend([len(files),len(raw),*fields(r)])
                files+=raw
            indices=[[r for _,r in rows].index(site) for site in output]
            assert len(indices)==len(set(indices))==len(rows)
            packet=words(len(rows))+string(lines[0])
            for text,note in zip(lines[1:],notes):
                packet+=string(text)+string(note)
            yield [kind,list(files),data,key or '',key is not None,list(packet),indices]
        else:assert kind=='authored'

def replay(oracle):
    body=[(oracle/'site_vectors.lsrk').read_text()]
    ids={}
    b=lambda v:str(v).lower()
    arr=lambda data:lit(bytes(data))
    for kind,*v in cases(oracle):
        i=ids.get(kind,0)
        ids[kind]=i+1
        if kind=='missing':
            key,t,p,c,r,e,g,out=v
            test=f'xcli_a_missing_test(key: {lit(key)}, guidance: {lit(t)}, present: {b(p)}, count: {c}, ranged: {b(r)}, explicit: {b(e)}, requested: {b(g)}, expected: {arr(out)})'
        if kind=='style':
            key,pos,num=v
            test=f'xcli_a_style_test(key: {lit(key)}, name: {pos}, want: {num})'
        if kind=='duplicate':
            key,old,a,z,n,result=v
            test=f'xcli_admit_duplicate(key: {lit(key)}, previous: {lit(old)}, wanted: {arr(a)}, other: {arr(z)}, count: {n})=={b(result)}'
            previous=string(old)+words(len(z))+bytes(z)
            test+=f' and xcli_admit_previous(key: {lit(key)},wanted: {arr(a)},rows: {lit(previous)},count: {n})=={b(result)}'
        if kind=='finding':
            files,data,key,p,out,indices=v
            test=f'xcli_a_finding_test(files: {arr(files)}, raw: {arr(data)}, key: {lit(key)}, present: {b(p)}, expected: {arr(out)}, ids: {arr(indices)})'
        body.append(f"""pub fn test_xcli_site_{kind}_{i}() -> bool:
	facets fuel
	return {test}""")
    return '\n'.join(body)+'\n'

def wasm(oracle,w):
    (w/'admissions.json').write_text(json.dumps(list(cases(oracle))))
