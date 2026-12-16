import shutil,os,subprocess,re
from pathlib import Path

def overlay(tree,out):
    work=out/'overlay'
    if not work.exists():
        shutil.copytree(tree,work,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    crate=work/'text/android'
    adapter(tree,crate/"src")
    shutil.copyfile('oracle/adapter/build.rs',crate/'build.rs')
    for folder in ['text/android/tests','android/hybrid/tests','android/hybrid/src']:
        for p in (tree/folder).rglob('*.rs'):
            assert p.read_bytes()==(work/p.relative_to(tree)).read_bytes()
    return work

def integration(tree,out):
    work=overlay(tree,out)
    results={}
    for package,features in [('exact-text-android',[]),('exact-android',['--features','tier2-text'])]:
        args=['cargo','test','--offline','--locked','-p',package]+features
        env=dict(os.environ,TA_ABI=str(out),RUST_TEST_THREADS='2',RUSTFLAGS='--cfg exact_tier2_text --cfg exact_typography')
        path=out/(package+'.log')
        with path.open('w') as dest:
            status=subprocess.call(args,cwd=work,env=env,stdout=dest,stderr=subprocess.STDOUT)
        log=path.read_text()
        if status: print(log[-4000:]); raise RuntimeError(package+' failed')
        n=sum(map(int,re.findall(r'test result: ok. (\d+) passed',log)))
        assert n and 'FAILED' not in log
        if features: assert 'tier2_android_session_emits_exgl_v3_tail_and_invalidates_env ... ok' in log
        else: assert n==5
        results[package]={'passed':n,'ignored':len(re.findall(r'\.\.\. ignored',log)),'command':'RUSTFLAGS="'+env['RUSTFLAGS']+'" '+' '.join(args)}
        print(package,n,'passed')
    return results

def adapter(tree,src):
    original=(tree/'text/android/src/lib.rs').read_text()
    data=original[original.index('/// Default regular'):original.index('const MAX_FALLBACK')]
    data+=original[original.index('/// A single shaped'):original.index('/// Exact UTF-16')]
    (src/'boundary.rs').write_text(data)
    shutil.copyfile('oracle/adapter/lib.rs',src/'lib.rs')
