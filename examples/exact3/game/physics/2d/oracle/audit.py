"""Quick native ABI comparison for kmutate. Read parameter passing from the emitted header."""
import ctypes as c
import struct,re
from replay import signature,result_types,equal_result

class Slice(c.Structure):
    _fields_=[('ptr',c.POINTER(c.c_uint32)),('len',c.c_uint32)]

def compare(code,rows,directory,bypass=False,header_name='p2.h',first_failure=False):
    outputs=result_types(code)
    rejected=set()
    header=(directory/'abi'/header_name).read_text()
    library=c.CDLL(str(directory/'audit.so'))
    types={k:signature(','.join(v.strip().splitlines()).replace('\t',''))
           for k,v in re.findall(r'(?m)^record (\w+):\n((?:\t.+\n)+)',code)}
    api={k:(signature(a),r) for k,a,r in re.findall(r'(?m)^pub fn p2_(\w+)\((.*)\) -> (\w+):',code)}
    ct=dict(u32=c.c_uint32,u64=c.c_uint64,f32=c.c_float,f64=c.c_double,bool=c.c_bool)
    ct['Slice[u32]']=Slice
    def ctype(key):
        if key not in ct:
            fields=[(k,ctype(t)) for k,t in types[key]]
            ct[key]=type(key,(c.Structure,),dict(_fields_=fields))
        return ct[key]
    def pack(key,inputs):
        if key.startswith('Slice[') and key!='Slice[u32]':
            rows=next(inputs)
            item=key[6:-1]
            view=ct.setdefault(key,type('View'+item,(c.Structure,),dict(_fields_=[('ptr',c.POINTER(ctype(item))),('len',c.c_uint32)])))
            data=(ctype(item)*len(rows))(*(pack(item,iter(r)) for r in rows))
            return view(data,len(data))
        if key in types:return ctype(key)(*(pack(t,inputs) for k,t in types[key]))
        n=next(inputs)
        if key=='Slice[u32]':return Slice((c.c_uint32*len(n))(*n),len(n))
        if key in ['f32','f64']:return ctype(key).from_buffer_copy(n.to_bytes(c.sizeof(ctype(key)),'little'))
        return ctype(key)(n)
    def unpack(key,obj):
        if key in types:
            for k,t in types[key]:yield from unpack(t,getattr(obj,k))
        elif key in ['f32','f64']:
            yield int.from_bytes(struct.pack('<f' if key=='f32' else '<d',obj),'little')
        else:yield int(obj)
    declarations={name:re.search('laser_p2_'+name+r'\((.*)\);',header)[1].split(',') for name in api}
    failures=0
    for i,(name,args,want) in enumerate(rows):
        inputs=iter(args)
        params,result=api[name]
        out=ctype(result)()
        fn=getattr(library,'laser_p2_'+name)
        decl=declarations[name]
        def value(k,t):
            if k.startswith('edit '):
                n=next(inputs)
                return Slice((c.c_uint32*n)(),n)
            return pack(t,inputs)
        values=[value(k,t) for k,t in params]
        assert len(decl)==len(values)+1 and not list(inputs)
        status=0 if bypass else fn(*[c.byref(v) if '*' in d else v for v,d in zip(values,decl)],c.byref(out))
        actual=list(unpack(result,out if result in types else out.value))
        if name=='arrange':
            actual=[actual]+[v.ptr[:len(expected)] for v,expected in zip(values[-3:],want[1:])]
        if name=='schedule':
            actual=[actual]+[values[k].ptr[:len(expected)] for k,expected in zip([6,11,12],want[1:])]
        if name=='sleep':
            actual=[actual,values[-1].ptr[:len(want[1])]]
        if name in ('pass','batch'):
            actual=[actual]+[v.ptr[:v.len] for v in values[-2:]]
        if status or not equal_result(outputs,name,actual,want):
            if bypass:
                rejected.add(name)
                continue
            print(i,name,status,args,want,actual)
            failures+=1
            if first_failure:raise SystemExit(1)
    if bypass:
        assert rejected==set(api),('bypassed entries accepted',set(api)-rejected)
        return sorted(rejected)
    print('Compared',len(rows),'mismatches',failures)
    if failures:raise SystemExit(1)
