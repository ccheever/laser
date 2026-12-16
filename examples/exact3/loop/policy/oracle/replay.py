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
    if op=='bounds':
        file,text=map(lit,xs)
        body+=array('bounds',[541]*3)
        body+=f'\tlet n=lo_policy_bounds(file: {file}, s: {text}, {scratch}, edit bounds: bounds.as_mut_slice(), {end})\n'
        for i,v in enumerate(answer.get('Ok',[541]*3)):
            body+=f'\tif bounds[{i}]!={v}: return false\n'
    elif op=='public':
        body+=f'\tlet n=pt_run(op: 3, before: {lit(xs[0])}, after: {lit(xs[1])}, message: b"", retired: b"", files: b"", {scratch}, {end})\n'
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
    return body+check(answer)

def tests():
    for i,line in enumerate(Path('oracle/pieces.jsonl').read_text().splitlines()):
        row=json.loads(line)
        yield f'pub fn test_lo_policy_{row[0]}_{i}() -> bool:\n\tfacets no_gc, fuel\n'+piece(row)
