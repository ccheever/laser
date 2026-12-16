"""Measure both optimized call sites and compare the callable method by bits."""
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


def compare(c, here, env, count=16384):
    source=(here/'float.rs').read_text()
    # Taking the actual fn pointer keeps register allocation at the
    # caller from selecting which NaN survives the add.
    callable_method=source.replace('v.of(&r)', 'side(v,&r)',1).replace(
        'v.of(e.segment(1, 0).unwrap())','side(v,e.segment(1, 0).unwrap())').replace(
        'env::link();','env::link(); let side=std::hint::black_box(SegmentVar::of as fn(SegmentVar,&Rect)->f32);')
    assert callable_method.count('side(v,')==2
    streams={'float':[], 'float_call':[]}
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
                subprocess.run([exe,str(count)],stdout=stream,check=True)
            results.append(path.read_bytes())
    a,b=streams['float_call']
    if a!=b:
        i=next((i for i,(x,y) in enumerate(zip(a,b)) if x!=y),min(len(a),len(b)))
        raise AssertionError(('float mismatch',i,a[i:i+12].hex(),b[i:i+12].hex()))
    assert len(a)>count*400
    differences=[]
    for i,(stock,overlay,method) in enumerate(zip(*map(frames,streams['float']),frames(a),strict=True)):
        assert overlay==method,(i,'adapter changed with inlining')
        if stock==overlay: continue
        for j,(x,y) in enumerate(zip(stock,overlay)):
            if x==y: continue
            # Keep each difference. The two stock sites operate on the
            # same Rect. Both input NaNs must be visible in the results.
            pair={15:111,16:114,111:15,114:16}
            assert j in pair and stock[pair[j]]==y,(i,j,x,y)
            origin=6 if j in (16,114) else 7
            operands=[stock[origin],stock[origin+2]]
            assert all((n&0x7fffffff)>0x7f800000 for n in operands)
            assert {x,y}=={n|0x400000 for n in operands}
            differences.append(dict(case=i,word=j,stock=hex(x),overlay=hex(y)))
    assert i+1==count
    result=dict(seed='5ba771813139278f',cases=count,bytes=len(a),sha256=hashlib.sha256(a).hexdigest(),
                method_differences=0,inline_differences=differences)
    print('float comparison',count,'method exact, inline differences',len(differences),flush=True)
    return result
