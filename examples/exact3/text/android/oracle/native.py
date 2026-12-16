from pathlib import Path
import os,subprocess,shutil,re
import integrate

def compile_adapter(tree,out,run,flags,mutate=False,skip=None):
    src=out/'api'
    src.mkdir(exist_ok=True)
    integrate.adapter(tree,src)
    os.environ['TA_ABI']=str(out)
    path=src/'lib.rs'
    if skip: skip(src/'jni.rs')
    if mutate:
        text=path.read_text()
        # The adapter entry is bypassed before it can reach its K binding.
        patches={
            'let n = s.step(':('step','return vec![0];'),
            'assert!(self.0.get_mut().fill(':('fill','return;'),
            'self.0.borrow_mut().offset(':('offset','return 0;'),
            'let mut column:':('monotone','return;'),
            'let n = k::ta_wire(':('decode','return None;'),
            'let n = src.catalogue(':('transfer','return;')}
        for needle,(name,body) in patches.items():
            assert text.count(needle)==1,needle
            text=text.replace(needle,'if std::env::var("TA_SKIP").as_deref()==Ok("'+name+'"){'+body+'}\n        '+needle)
        path.write_text(text)
    lib=out/('libfault.rlib' if mutate or skip else 'libta_adapter.rlib')
    run(*flags,'--crate-name','ta_adapter','--crate-type','rlib',path,'-Awarnings',
        '-Lnative='+str(out),'-lstatic=android','-lstatic=owned','-lstatic=jni_owner','-o',lib)
    return [*flags,'-Lnative='+str(out),'--extern=ta_adapter='+str(lib)]

def binary(name,flags,out,run):
    run(*flags,Path('oracle/'+name+'.rs').resolve(),'-o',name)
    return out/name

def generated(tree,out,run,flags):
    linked=compile_adapter(tree,out,run,flags)
    scaling=[]
    for row in run(binary('scale',linked,out,run)).splitlines():
        n,rust,k,faces,rb,kb=map(int,row.split())
        assert faces==n+1
        print('catalogue',n,'Rust ns',rust,'K ns',k,'Rust bytes',rb,'adapter bytes',kb,flush=True)
        scaling.append(n)
    assert scaling==[1000,2000,4000,8000]
    result=run(binary('generated',linked,out,run))
    maps,valid,bad,long_names=map(int,result.split())
    assert maps==valid+bad==1000000 and valid and bad and long_names==512
    # Compile the same observer against both implementations. Include
    # the test assertions and compare every recorded field and call.
    def probe(args):
        args=[x for x in args if not x.startswith('--extern=exact_text_android=')]
        args=[x.replace('--extern=ta_adapter=','--extern=exact_text_android=') for x in args]
        return binary('fixtures',args,out,run)
    reference=run(out/'fixtures')
    assert run(probe(linked))==reference
    fault=probe(compile_adapter(tree,out,run,flags,True))
    assert run(fault)==reference
    rejected=[]
    for name in ['step','fill','offset','monotone','decode','transfer']:
        r=subprocess.run([fault],cwd=out,capture_output=True,text=True,env=dict(os.environ,TA_SKIP=name))
        assert r.returncode or r.stdout!=reference,name
        rejected.append(name)
    paged=compile_adapter(tree,out,run,[*flags,'--cfg','ta_small_pages'])
    observations=int(run(binary('pages',paged,out,run)))
    assert observations>0
    return dict(paged_observations=observations,catalogue_sizes=scaling,maps=maps,maximum_face_cases=long_names,valid_wires=valid,rejected_wires=bad,bypasses_refused=rejected)
