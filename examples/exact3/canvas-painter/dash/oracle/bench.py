import os,re,shutil,statistics,sys

def bench(run,src,work,target,rust):
    names=['exact-canvas-painter','exact-canvas-painter-dash','exact-gpu-painter']
    run(0,'cargo','build','--release','--offline','--locked',*[arg for name in names for arg in ('-p',name)],cwd=rust)
    out=target/'release'
    args=['-Ldependency='+str(d) for d in sorted({p.parent for p in out.rglob('*.rlib')})]
    for name in names:
        lib=name.replace('-','_')
        args.extend(['--extern',lib+'='+str(out/('lib'+lib+'.rlib'))])
    run(0,'rustc','--crate-name=dash_k','--crate-type=rlib','--edition=2021','-Copt-level=3','-Cpanic=abort',src/'oracle/adapter/binding.rs','-L',work,'-lstatic=unit')
    run(0,'rustc','--edition=2024','-Cpanic=abort','-Copt-level=3','-Ccodegen-units=1',
        '--extern','dash_k=libdash_k.rlib','-L',work,*args,src/'oracle/bench.rs','-o','bench')
    print('line16384, 128 cuts per sample, elapsed ns, peak process KiB')
    print('round first rust_ns k_ns rust_KiB k_KiB hash rust_control_a_ns rust_control_b_ns')
    baseline=None
    samples=[]
    os.environ.pop('DASH_TRACE',None)
    timer=shutil.which('time',path=os.defpath) or shutil.which('time')
    os.environ['LC_ALL']='C'
    def sample(mode):
        nonlocal baseline
        # Avoid counting the Python parent's address space at fork.
        if sys.platform=='darwin':
            output=run(0,timer,'-l','./bench',mode)
            rss=int(re.search(r'(\d+)\s+maximum resident set size',output)[1])//1024
            ns,digest=map(int,output.splitlines()[0].split())
        else:
            output=run(0,timer,'-f','%M','./bench',mode)
            ns,digest,rss=map(int,output.split())
        if baseline is None: baseline=digest
        assert baseline==digest
        return ns,rss
    for i in range(9):
        results={}
        order=['rust','k'][::1 if i%2==0 else -1]
        for mode in order:
            results[mode]=sample(mode)
        a,b=results['rust'],results['k']
        samples.append((a[0],b[0],a[1],b[1]))
        print(i,order[0],*samples[-1],baseline,sample('rust')[0],sample('rust')[0])
    print('medians',*[statistics.median(field) for field in zip(*samples)])
