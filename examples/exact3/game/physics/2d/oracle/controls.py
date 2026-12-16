"""Build separate honest and Rust-answer variants for every generated binding."""
import re,json
from pathlib import Path
from replay import signature

def controls(s,run,code,rows):
    abi=(s/'abi/p2.rs').read_text()
    types={k:signature(','.join(v.strip().splitlines()).replace('\t',''))
           for k,v in re.findall(r'(?m)^record (\w+):\n((?:\t.+\n)+)',code)}
    exports=re.findall(r'(?m)^pub fn p2_(\w+)\((.*)\) -> Result<(\w+), LaserError>',abi)
    assert len(exports)==len({r[0] for r in rows})
    variants=[]
    for name,args,result in exports:
        _,inputs,want=next(r for r in rows if r[0]==name)
        if name in ('batch','pass','sleep','schedule','arrange'):want=want[0]
        def make(t,it):
            if t.startswith('&mut '):return '&mut vec![0u32;'+str(next(it))+']'
            if t.startswith('&'):return '&'+make(t[1:],it)
            if t.startswith('['):
                items=next(it)
                return '['+','.join(make(t[1:-1],iter(x if isinstance(x,list) else [x])) for x in items)+']'
            if t in types:
                return t+'{'+','.join(k+': '+make(ft,it) for k,ft in types[t])+'}'
            n=next(it)
            if t=='bool':return str(bool(n)).lower()
            if t in ('f32','f64'):return t+'::from_bits('+str(n)+')'
            return str(n)+t
        it=iter(inputs)
        call='p2_'+name+'('+','.join(make(t,it) for _,t in signature(args))+').unwrap()'
        assert not list(it),name
        it=iter(want)
        answer=make(result,it)
        assert not list(it),name
        member=''
        t=result
        while t in types:
            k,t=types[t][0]
            member+='.'+k
        # Flip a single bit in the value delivered by K. A wrapper that
        # calls K but discards its answer masks this fault.
        path='actual'+member
        change=path+' ^ 1'
        if t=='bool':change='!'+path
        if t in ('f32','f64'):change=t+'::from_bits('+path+'.to_bits() ^ 1)'
        read=member+('.to_bits()' if t in ('f32','f64') else '')
        variants.append(f"""
#[inline(never)]
fn via_{name}<const SUBSTITUTE:bool>(fault:bool)->{result} {{
    let mut actual={call};
    if fault {{ {path}={change}; }}
    if SUBSTITUTE {{ {answer} }} else {{ actual }}
}}
fn depends_{name}<const SUBSTITUTE:bool>() {{
    let expected=({answer}){read};
    assert_eq!(via_{name}::<SUBSTITUTE>(false){read},expected);
    assert_ne!(via_{name}::<SUBSTITUTE>(true){read},expected,"masked a changed K answer");
}}
#[test]
fn check_{name}() {{ depends_{name}::<false>() }}
#[test]
fn bypass_{name}() {{ depends_{name}::<true>() }}
""")
    (s/'controls.rs').write_text('use p2_bridge::*;\n'+''.join(variants))
    run('rustc','--edition=2021','--test','controls.rs','-L.','--extern','p2_bridge=libp2_bridge.rlib','-o','controls')
    output=run(s/'controls','--test-threads=1','check_')
    failures=run(s/'controls','--test-threads=1','bypass_',negative=True)
    (s/'controls.log').write_text(output+failures)
    names=sorted(re.findall(r'^test check_(\w+) \.\.\. ok$',output,re.M))
    assert names==sorted(n for n,_,_ in exports),names
    rejected=sorted(re.findall(r'^test bypass_(\w+) \.\.\. FAILED$',failures,re.M))
    assert rejected==names and failures.count('masked a changed K answer')==len(names)
    return dict(entries=len(exports),refused=len(rejected),operations=rejected)

def lifetime(s,run,code,rows):
    import ctypes
    from audit import compare
    folder=s/'lifetime'
    folder.mkdir(exist_ok=True)
    if not (folder/'abi').exists():(folder/'abi').symlink_to(s/'abi')
    run('clang','-O2','-fPIC','-shared','-ffp-contract=off','-Iabi',Path('oracle/lifetime.c').resolve(),'-lm','-o','lifetime/audit.so')
    lib=ctypes.CDLL(str(folder/'audit.so'))
    for method in (lib.outstanding,lib.high_water,lib.acquired):method.restype=ctypes.c_uint64
    counts={}
    for op in ('pass','batch','sleep','arrange'):
        candidates=[r for r in rows if r[0]==op and r[2][0][0]==0]
        row=max(candidates,key=lambda r:len(r[1][0]))
        # The small reference inputs fit the 1024-byte inline arena.
        # Cross that threshold with unreferenced, all-zero bodies. The
        # real row and group inputs and their Rust answers stay intact.
        _,args,answer=json.loads(json.dumps(row))
        n=300
        if op=='arrange':
            # Identical keys, no sorting budget, forced scalar fallback.
            key=[1,0]+[0]*10
            args=[[key]*n,[],[2,2],[],0,True,2,n,n*6]
            answer=[[0,0,0,0,0,0],[0,0],list(range(n)),[]]
        else:
            index,width={'sleep':(0,5),'batch':(1,7),'pass':(1,3)}[op]
            args[index]+=[[0]*len(args[index][0])]*n
            args[-1]+=width*n
            answer[-1]+=[0]*(width*n)
        before=lib.acquired()
        cases=[[op,args,answer]]*64
        compare(code,cases,folder)
        counts[op]=dict(calls=len(cases),allocated=lib.acquired()-before,live=lib.outstanding())
        assert lib.acquired()>before and not lib.outstanding(),counts
    assert lib.acquired()>0
    return dict(operations=counts,peak_blocks=lib.high_water(),allocated=lib.acquired(),live=lib.outstanding())

def zero_probe(s,run,code,ieee):
    from audit import compare
    run('rustc','-O',Path('oracle/zeros.rs').resolve(),'-o','zeros')
    pairs=[list(map(int,line.split())) for line in run(s/'zeros').splitlines()]
    sign=1<<31
    assert {(x,y) for x,y,_,_ in pairs}=={(a,b) for a in (0,sign) for b in (0,sign)}
    probes=[]
    for x,y,lo,hi in pairs:
        # max(a,b) = -min(-a,-b) under either target's zero rule.
        for a,b,want in [(x,y,lo),(x^sign,y^sign,hi^sign)]:
            probes.append(['capture',[b,0,1,1065353216,1065353216,a,1,int(ieee)],[0,want,1,0]])
    compare(code,probes,s)
    return dict(order=['a','b','min','max'],pairs=pairs,matches=len(probes))
