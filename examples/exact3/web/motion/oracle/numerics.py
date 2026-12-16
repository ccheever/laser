"""Rebuild just the Rust oracle's two platform call sites in scratch."""
import json
from pathlib import Path
import shutil


def routed_motion(work,rust):
    src=work/'math-motion'
    shutil.copytree(rust/'motion/src',src,dirs_exist_ok=True)
    for name,old,new in [('runtime.rs','d_rad.sin_cos()','libm::sincos(d_rad)'),
                         ('arena/step.rs','lock_angle_rad.tan()','libm::tan(lock_angle_rad)')]:
        p=src/'gesture'/name
        code=p.read_text()
        assert code.count(old)==1
        p.write_text(code.replace(old,new))
    return src


def numerics(run, cargo, work, rust, env):
    assets={}
    for line in cargo('build','--release','--message-format=json').splitlines():
        row=json.loads(line)
        for f in row.get('filenames',[]):
            if f.endswith('.rlib'):
                assets[row['target']['name']]=f
                if row['target']['name']=='libm':
                    assert row['package_id'].endswith('#libm@0.2.16'),row['package_id']
    opt=['rustc','--edition=2021','-O','-Cpanic=abort']
    deps=[]
    for name in ['libm','exact_color','exact_num']:
        deps+=['--extern',name+'='+assets[name],'-Ldependency='+str(Path(assets[name]).parent)]
    binding=dict(env,BINDINGS=str(work/'webmotion.rs'))
    run(*opt,'oracle/math.rs',*deps,'-L',work,'-lstatic=wm','-o',work/'math',env=binding)
    result={}
    for line in run(work/'math').splitlines():
        fn,n,diff,max_ulp,other=line.split()
        result[fn]=dict(samples=int(n),platform_differences=int(diff),
                        max_finite_ulp=int(max_ulp),nonfinite_differences=int(other))
    assert len(result)==10 and all(v['samples'] for v in result.values())
    print('Shared libm comparisons',result,flush=True)
    src=routed_motion(work,rust)
    motion=work/'libexact_motion.rlib'
    web=work/'libmath_web.rlib'
    port=work/'libk_web.rlib'
    run(*opt,'--crate-type=rlib','--crate-name=exact_motion',src/'lib.rs',*deps,'-o',motion)
    for name,path,out in [('math_web',rust/'web/motion/src/lib.rs',web),
                          ('k_web','oracle/adapter/lib.rs',port)]:
        run(*opt,'--crate-type=rlib','--crate-name='+name,path,*deps,
            '--extern','exact_motion='+str(motion),'-o',out,env=binding)
    def trace(name,lib,m):
        target=work/('rotation-'+name)
        run(*opt,'oracle/rotation.rs',*deps,'--extern','web='+str(lib),
            '--extern','exact_motion='+str(m),'-Ldependency='+str(Path(m).parent),
            '-Lnative='+str(work),'-lstatic=wm','-o',target)
        return run(target).splitlines()
    reference=trace('libm',web,motion)
    actual=trace('k',port,motion)
    stock=trace('platform',assets['exact_web_motion'],assets['exact_motion'])
    assert len(actual)==len(reference)==len(stock)==2002
    count=max_ulp=0
    def rank(x):
        v=int(x,16)
        return (v ^ ((1<<64)-1)) if v>>63 else v | (1<<63)
    for i,(ref,k,platform) in enumerate(zip(reference,actual,stock)):
        assert ref==k,('rotation',i,ref,k)
        if platform!=ref:
            count+=1
            for x,y in zip(platform.split(),ref.split()):
                max_ulp=max(max_ulp,abs(rank(x)-rank(y)))
    result['photo_rotation']=dict(samples=len(reference)-2,platform_differences=count,max_ulp=max_ulp)
    print('Rotation comparison',result['photo_rotation'],flush=True)
    return result


def platform_trace(reference, stock):
    """Report differences in numeric words from the same API input sequence."""
    assert len(reference)==len(stock)
    differing=words=largest=0
    def rank(bits):
        return ~bits & ((1<<64)-1) if bits>>63 else bits | (1<<63)
    for i,(left,right) in enumerate(zip(reference,stock)):
        def split(line):
            meta,data=line.split('|')
            n=int(meta.split()[0])
            nums=[int(x,16) for x in data.split()]
            return (meta,nums[:n]),nums[n:]
        inp,a=split(left)
        other,b=split(right)
        assert inp==other and len(a)==len(b),i
        changed=False
        for x,y in zip(a,b):
            if x==y or min(x & ((1<<63)-1),y & ((1<<63)-1))>0x7ff0000000000000:
                continue
            words+=1
            changed=True
            largest=max(largest,abs(rank(x)-rank(y)))
        differing+=int(changed)
    return dict(calls=len(reference),different_calls=differing,different_words=words,max_ulp=largest)
