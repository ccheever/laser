"""Compare numbers by bits except NaNs, and retain every raw difference."""
from itertools import zip_longest
import hashlib
import struct
import subprocess


def frames(data):
    # Six f64 results, 135 binary32 words, then the length-prefixed CSS.
    p=0
    while p<len(data):
        frame=struct.unpack_from('<6Q136I',data,p)
        p+=48+136*4
        yield frame[:-1]+(data[p:p+frame[-1]],)
        p+=frame[-1]
    assert p==len(data)


def differences(i,stock,overlay):
    assert stock is not None and overlay is not None,('truncated stream',i)
    if stock==overlay: return []
    assert stock[-1]==overlay[-1],('CSS',i,stock[-1],overlay[-1])
    changes=[]
    for j,(x,y) in enumerate(zip(stock[:-1],overlay[:-1])):
        if x==y: continue
        mask,inf=((0x7fffffffffffffff,0x7ff0000000000000) if j<6 else (0x7fffffff,0x7f800000))
        assert x&mask>inf and y&mask>inf,('float mismatch',i,j,hex(x),hex(y))
        changes.append(dict(case=i,word=j,stock=hex(x),overlay=hex(y)))
    return changes


def compare(c, here, env, count=16384):
    source=(here/'float.rs').read_text()
    # Taking the actual fn pointer keeps register allocation at the
    # caller from selecting which NaN survives the add.
    callable_method=source.replace('v.of(&r)', 'side(v,&r)',1).replace(
        'v.of(e.segment(1, 0).unwrap())','side(v,e.segment(1, 0).unwrap())').replace(
        'env::link();','env::link(); let side=std::hint::black_box(SegmentVar::of as fn(SegmentVar,&Rect)->f32);')
    assert callable_method.count('side(v,')==2
    streams={'float':[], 'float_call':[]}
    ceil={}
    for key in ('stock','integrated'):
        ex=c.work/key/'kernel/style/examples'
        (ex/'float.rs').write_text(source)
        (ex/'float_call.rs').write_text(callable_method)
        c.cargo(key,'build','--example','float','--example','float_call',
                '-p','exact-kernel-style',env=env if key=='integrated' else None)
        for name,results in streams.items():
            exe=c.target/key/'release/examples'/name
            path=c.work/(key+'-'+name+'.bits')
            with path.open('wb') as stream:
                run=subprocess.run([exe,str(count)],stdout=stream,stderr=subprocess.PIPE)
            if run.returncode:
                raise RuntimeError((key,name,run.stderr.decode(errors='replace')))
            label,n,changed,ulp=run.stderr.split()
            assert label==b'ceil' and int(n)>0
            ceil[key+'_'+name]=dict(cases=int(n),differences=int(changed),max_ulp=int(ulp))
            results.append(path.read_bytes())
    results={}
    for name,(a,b) in streams.items():
        changes=[]
        cases=0
        for i,(stock,overlay) in enumerate(zip_longest(frames(a),frames(b))):
            changes.extend(differences(i,stock,overlay))
            cases+=1
        assert cases==count
        results[name]=dict(cases=cases,bytes=len(a),stock_sha256=hashlib.sha256(a).hexdigest(),
                           overlay_sha256=hashlib.sha256(b).hexdigest(),nan_bit_differences=changes)
        print(name,cases,'cases, NaN bit differences',len(changes),flush=True)
    return dict(ceil=ceil,seed='5ba771813139278f',comparison='NaNs by class, other values by bits',**results)
