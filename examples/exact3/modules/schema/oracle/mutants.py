"""Share unchanged K callees, never mutated ones, between independent trials."""
from collections import defaultdict
import ctypes as c
import json, re, shlex, os
from pathlib import Path
from selection import select
from replay import replay

head=re.compile(r'(?m)^(?:@export_abi\n)?(?:pub )?(?:fn|record|const|sum) (\w+)')

def clone(part,index,job,old,new):
    decls=list(head.finditer(part))
    key=job if job.startswith('test_ms_limit_') else 'ms_'+job
    names={m[1]:part[m.start():decls[i+1].start() if i+1<len(decls) else len(part)]
           for i,m in enumerate(decls)}
    target=next(k for k,v in names.items() if old in v)
    assert 'fn '+target+'(' in names[target] or 'const '+target+':' in names[target],(job,target)
    # Only clone declarations on a path from the tested entry to the
    # changed definition. Other declarations are identical in every copy.
    copied={target}
    refs={k:set(re.findall(r'\b\w+\b',v)) & names.keys() for k,v in names.items()}
    while True:
        parents={k for k,v in refs.items() if v & copied}
        if parents<=copied: break
        copied|=parents
    assert key in copied
    prefix=f'seed_{index}_'
    root=('test_' if key.startswith('test_') else '')+prefix+key
    rename={k:(prefix.upper() if k.isupper() else prefix)+k for k in copied}
    rename[key]=root
    # Do not change a string literal, even when it contains a callee name.
    symbol=re.compile(r'b"(?:[^"\\]|\\.)*"|//[^\n]*|\b(?:'+'|'.join(sorted(copied))+r')\b')
    names[target]=names[target].replace(old,new,1)
    blocks=[]
    for k,src in names.items():
        if k not in copied:continue
        if k!=key:
            src=src.removeprefix('@export_abi\n').removeprefix('pub ')
        blocks.append(symbol.sub(lambda m:rename.get(m[0],m[0]),src))
    return root,'\n'.join(blocks)

class Slice(c.Structure):
    _fields_=[('ptr',c.c_void_p),('len',c.c_uint32)]

def differs(fn,row,kinds):
    name,src,ok,text=row
    answer=bytes.fromhex(text) if name=='materialize' or (name=='add_sources' and ok and src[9]==7) else text.encode()
    # Use the same capacities as the passing fixed replay, including
    # scratch and tape. A refusal in that exact buffer is observable.
    test=replay(0,row)
    sizes={key:int(n) for key,n in re.findall(r'var (\w+): FixedArray\[u(?:8|32), (\d+)\]',test)}
    order=re.findall(r'edit \w+: (\w+)\.as_mut_slice\(\)',test)
    assert len(kinds)==len(order),(name,kinds,order)
    arrays=[c.create_string_buffer(bytes(src))]+[c.create_string_buffer(sizes[k]*w) for k,w in zip(order,kinds)]
    args=[Slice(c.addressof(v),n) for v,n in zip(arrays,[len(src)]+[sizes[k] for k in order])]
    result=c.c_int64()
    if fn(*args,c.byref(result))!=0:return True
    return result.value!=(-2 if ok is None else len(answer) if ok else -3-len(answer)) or arrays[-1].raw[:len(answer)]!=answer

def batches(body,parts,mutations,vectors,d,run,laser):
    jobs=defaultdict(list)
    for i,v in enumerate(vectors):jobs[v[0]].append((i,v))
    refused={}
    for start in range(0,len(mutations),32):
        blocks=[body]
        cases={}
        for index,line in enumerate(mutations[start:start+32],start):
            job,old,new=line.split('\t')
            root,src=clone(parts[job],index,job,old,new)
            blocks.append(src)
            cases[root]=(job,index,line)
        name=f'faults_{start}'
        path=d/(name+'.lsrk')
        path.write_text('\n'.join(blocks))
        run(laser,'build',path,'--dev','--emit-abi','.', '--static-lib','lib'+name+'.a')
        so=d/(name+'.so')
        run(*shlex.split(os.environ.get('CC') or 'clang'),'-shared','-fPIC','-ffp-contract=off','-O0',name+'.c','-o',so,'-lm')
        lib=c.CDLL(str(so))
        witnesses={}
        source=path.read_text()
        for root,(job,index,line) in cases.items():
            if root.startswith('test_'):
                witnesses[root]=line
                continue
            fn=getattr(lib,'laser_'+root)
            signature=re.search(r'pub fn '+root+r'\(([^)]*)\)',source)[1]
            kinds=[4 if k=='u32' else 1 for k in re.findall(r'Slice\[(u8|u32)\]',signature)[1:]]
            fn.argtypes=[Slice]*(len(kinds)+1)+[c.POINTER(c.c_int64)]
            fn.restype=c.c_uint32
            ordered=sorted(jobs[job],key=lambda pair:len(pair[1][1])+len(pair[1][3]))
            for i,v in ordered:
                if differs(fn,v,kinds):
                    break
            else:
                raise AssertionError(('no changed answer',line))
            code=replay(i,v)
            test=f'test_seed_{index}_{i}'
            blocks.append(code.replace(f'test_ms_{job}_{i}',test).replace('ms_'+job+'(',root+'('))
            witnesses[test]=line
        path.write_text('\n'.join(blocks))
        result=run(laser,'test',path,'--native-timeout-ms','3600000','--json',mutation='batch')
        entry,=result['entries']
        assert result['test_report_version']==2 and not result['entry_errors'] and entry['status']=='complete',result
        failed={t['name'] for t in entry['tests'] if t['status']=='failed'}
        assert failed==witnesses.keys() and not result['fuel_exhausted'],(witnesses.keys()-failed,failed-witnesses.keys(),result['failures'][:1])
        for test,line in witnesses.items():refused[line]=test
        print('Named faults refused',len(refused),flush=True)
    return refused
