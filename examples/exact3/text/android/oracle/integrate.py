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
    results['jni_table']=jni_overlay(work,out)
    return results

def adapter(tree,src):
    original=(tree/'text/android/src/lib.rs').read_text()
    data=original[original.index('/// Default regular'):original.index('const MAX_FALLBACK')]
    data+=original[original.index('/// A single shaped'):original.index('/// Exact UTF-16')]
    (src/'boundary.rs').write_text(data)
    for module in ['lib.rs','jni.rs','parts.rs']:
        shutil.copyfile('oracle/adapter/'+module,src/module)

def jni_overlay(work,out):
    # The stock macOS test binaries never construct an Android JNI bridge.
    # Run the same table observer as a separate client of the Cargo overlay.
    examples=work/'text/android/examples'
    examples.mkdir(exist_ok=True)
    code=Path('oracle/jni.rs').read_text()
    (examples/'jni_table.rs').write_text('use exact_text_android::jni as original;\n'+code)
    args=['cargo','run','--offline','--locked','-p','exact-text-android','--example','jni_table']
    env=dict(os.environ,TA_ABI=str(out),RUSTFLAGS='--cfg exact_tier2_text --cfg exact_typography')
    proc=subprocess.run(args,cwd=work,env=env,text=True,capture_output=True)
    if proc.returncode: print(proc.stderr[-3000:]); proc.check_returncode()
    assert proc.stdout==Path('oracle/jni.jsonl').read_text()
    return dict(command='RUSTFLAGS="'+env['RUSTFLAGS']+'" '+' '.join(args),host_sessions=len(proc.stdout.splitlines()))
