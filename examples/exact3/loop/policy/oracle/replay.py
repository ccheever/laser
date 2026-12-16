from pathlib import Path
import json

def lit(s):
    if isinstance(s,str): s=s.encode()
    return 'b"'+''.join(chr(x) if 32<=x<127 and x not in (34,92) else f'\\x{x:02x}' for x in s)+'"'

class Pack:
    def __init__(self):
        self.data=bytearray()
    def put(self,value):
        if value is None: return 2**64-1
        if isinstance(value,str): value=value.encode()
        v=len(self.data)<<32 | len(value)
        self.data.extend(value)
        return v

def array(name,values,kind='u64'):
    s=f'\tvar {name}: FixedArray[{kind},{max(1,len(values))}]=fixed_new()\n'
    s+=''.join(f'\t{name}[{i}]={v}\n' for i,v in enumerate(values))
    return s

loans="""	var t: FixedArray[u64,2048]=fixed_new()
	var b: FixedArray[u8,2048]=fixed_new()
	var events: FixedArray[u32,2048]=fixed_new()
	var raw: FixedArray[u8,2048]=fixed_new()
	var dst: FixedArray[u8,2048]=fixed_new()
"""
scratch='edit t: t.as_mut_slice(), edit b: b.as_mut_slice(), edit events: events.as_mut_slice(), edit raw: raw.as_mut_slice()'
end='edit dst: dst.as_mut_slice()'

def check(result):
    msg=result.get('Err','')
    code=(int('Err' in result)<<32)+len(msg.encode())
    return f'\treturn n=={code} and dst.as_slice().eq_at(0,{lit(msg)})\n'

def piece(row):
    op,*xs,answer=row
    body=loans
    if op=='apple':
        return f'\treturn lo_policy_test_apple(s: {lit(xs[0])}, want: {lit(answer)})\n'
    if op=='bounds':
        file,text=map(lit,xs)
        body+=array('bounds',[541]*3)
        body+=f'\tlet n=lo_policy_bounds(file: {file}, s: {text}, {scratch}, edit bounds: bounds.as_mut_slice(), {end})\n'
        for i,v in enumerate(answer.get('Ok',[541]*3)):
            body+=f'\tif bounds[{i}]!={v}: return false\n'
    elif op in ['public','validate','ceilings']:
        mode={'validate':1,'ceilings':2,'public':3}[op]
        old=lit(xs[0] if mode==3 else '')
        body+=f'\tlet n=pt_run(op: {mode}, before: {old}, after: {lit(xs[-1])}, message: b"", retired: b"", files: b"", {scratch}, {end})\n'
        if mode==2 and 'Ok' in answer:
            def frame(s):
                return s.replace('\x02','\x022').replace('\0','\x020')
            pairs=''.join(f'{frame(k)}\0{v}\0' for k,v in sorted(answer['Ok'].items()))
            return body+f'\treturn n=={len(pairs.encode())} and dst.as_slice().eq_at(0,{lit(pairs)})\n'
    else:
        assert op=='revision'
        a,z,msg,files,changed=xs
        pool=Pack()
        f=[]
        for path,blob,link in files:
            f.extend([pool.put(path),pool.put(link),pool.put(next(iter(blob.values()))),int('Err' in blob)])
        c=[pool.put(p) for p in changed]
        body+=array('f',f)+array('c',c)+array('sel',[0]*len(files),'u32')
        args=f'before: {lit(a)}, after: {lit(z)}, message: {lit(msg)}, data: {lit(pool.data)}, files: f.as_slice().take({len(f)}), changed: c.as_slice().take({len(c)}), edit selected: sel.as_mut_slice(), {scratch}, {end}'
        body+=f'\tlet n=lo_policy_transition(plan: false, {args})\n'
        body+=check(answer).replace('return ', 'if not (').rstrip()+'): return false\n'
        body+=f'\tlet plan=lo_policy_transition(plan: true, {args})\n'
        body+=check(answer).replace('return n==', 'if plan!=0: return plan==')
        if files:
            body+=array('obs',f)
            body+=f'\tif not lo_policy_test_stream(data: {lit(pool.data)}, files: f.as_slice(), selected: sel.as_slice(), edit observed: obs.as_mut_slice()): return false\n'
            args=args.replace('files: f.', 'files: obs.')
        body+=f'\tlet final=lo_policy_transition(plan: false, {args})\n'
        return body+check(answer).replace('return n==','return final==')
    return body+check(answer)

def tests():
    for name in ['pieces','owners']:
        cases=enumerate(Path('oracle',name+'.jsonl').read_text().splitlines())
        # Exercise nonempty tables before an empty-table loop fault can hang.
        for i,line in sorted(cases, key=lambda x:'source lines exceed ceiling' not in x[1]):
            row=json.loads(line)
            replay=owner if row[0] in ('parse','shared','auth','coverage') else piece
            yield f'pub fn test_lo_policy_{name}_{row[0]}_{i}() -> bool:\n\tfacets no_gc, fuel\n'+replay(row)

def project(table,pool):
    if not table: return []
    owners=table['owner']
    s=table['shared']
    return [len(owners),len(s)]+[pool.put(o['path']) for o in owners]+[pool.put(o['owner']) for o in owners]+[
        int(o.get('prose',False)) for o in owners]+[pool.put(row[k]) for row in s for k in ('file','array','key')]

def owner(row):
    op,table,*xs,answer=row
    body=loans
    if op=='parse':
        body+='\tvar rows: FixedArray[u32,2048]=fixed_new()\n'
        if len(table)>1024:
            body=body.replace('2048','16384')
        body+=f'\tlet n=lo_policy_parse(s: {lit(table)}, edit events: events.as_mut_slice(), edit raw: raw.as_mut_slice(), edit rows: rows.as_mut_slice(), edit buf: b.as_mut_slice(), edit table: t.as_mut_slice(), {end})\n'
        if 'Ok' in answer:
            p=Pack()
            v=project(answer['Ok'],p)
            for i,x in enumerate(v):
                if i<2 or 2+v[0]*2<=i<2+v[0]*3:
                    body+=f'\tif t[{i}]!={x}: return false\n'
                else:
                    value=p.data[x>>32:(x>>32)+(x&0xffffffff)]
                    body+=f'\tif as_u32(t[{i}])!={len(value)} or not raw.as_slice().eq_at(as_u32(t[{i}]>>32),{lit(value)}): return false\n'
        return body+check(answer)
    p=Pack()
    v=project(table,p)
    if op=='shared':
        return array('spec',v[2+3*v[0]:])+f'\treturn (lo_policy_shared(specs: spec.as_slice().take({3*v[1]}), text: {lit(p.data)}, file: {lit(xs[0])})!=LO_POLICY_NONE)=={str(answer).lower()}\n'
    if op=='coverage':
        names=[p.put(x) for x in xs[0]]
        body+=array('paths',v[2:2+v[0]])+array('names',names)
        body+=f'\tlet n=lo_policy_coverage(paths: paths.as_slice(), text: {lit(p.data)}, names: names.as_slice(), data: {lit(p.data)}, edit misses: events.as_mut_slice(), {end})\n'
        msg=''
        for i,s in enumerate(answer):
            msg+=s
            body+=f'\tif events[{i}]!={len(msg.encode())}: return false\n'
        return body+f'\treturn n=={len(answer)} and dst.as_slice().eq_at(0,{lit(msg)})\n'
    return auth(row)

def auth(row):
    _,main,merged,file,reads,asked,requests,reply=row
    text,data=Pack(),Pack()
    a=project(main,text)
    z=project(merged,text)
    body=array('a',a)+array('z',z)
    args=[]
    for v in reads:
        args.extend([int('Err' in v),data.put(next(iter(v.values())))])
    args.extend([2,0,2,0])
    calls=[(2,'')] if asked else []
    for name,old,*actual in requests:
        op=3 if old else 4
        calls.append((op,name))
        value=actual[0] if actual else (('leaf/' if old else 'leaf/n//') if name=='pkg' else None)
        args[2*op:2*op+2]=[int(value is None),data.put(value or '')]
    desc=[]
    value=''
    for r in reply:
        x,y=r['Ok'] if 'Ok' in r else [r['Err'],'']
        value+=x+y
        desc.extend([int('Err' in r),len(x.encode()),len(y.encode())])
    body+=array('args',args)+array('expected',desc,'u32')
    for op in range(2,5):
        body+=f'\targs[{2*op}]=2\n'
    params=f'main: a.as_slice(), merged: z.as_slice().take({len(z)}), text: {lit(text.data)}, file: {lit(file)}, args: args.as_slice(), data: {lit(data.data)}'
    for op,name in calls:
        code=(op<<32)+len(name.encode())
        body+=f'\tif not lo_policy_test_call({params}, code: {code}, expected: expected.as_slice().take(0), value: {lit(name)}): return false\n'
        body+=f'\targs[{op*2}]={args[op*2]}\n'
    return body+f'\treturn lo_policy_test_call({params}, code: {len(reply)}, expected: expected.as_slice().take({len(desc)}), value: {lit(value)})\n'
