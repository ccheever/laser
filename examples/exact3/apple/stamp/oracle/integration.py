"""Run unchanged test targets on a scratch copy with generated native bindings."""
import os,re,sys,subprocess,json
from pathlib import Path
work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'ast_work'
env=dict(os.environ,AST_LINK=str(work),RUST_TEST_THREADS='1',CARGO_NET_OFFLINE='true')
def integration(full=False):
    if not full:
        subprocess.run([sys.executable,'oracle/adapter/overlay.py'],check=True,env=env)
    checks=[]
    targets=[('exact-apple-tool','--lib')] if full else [('exact-apple-stamp',''),('exact-apple-tool','--test text_styles')]
    for package,args in targets:
        cmd=['cargo','test','--offline','--locked','-p',package,*args.split()]
        path=work/(package+('-lib' if full else '')+'.log')
        with path.open('w') as log:
            p=subprocess.run(cmd,cwd=work/'overlay',env=env,stdout=log,stderr=subprocess.STDOUT)
        text=path.read_text()
        counts=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;',text)
        if full: counts=counts[-1:]  # The library also prints nested test summaries.
        totals=dict(zip(('passed','failed','ignored'),map(sum,zip(*(map(int,c) for c in counts)))))
        checks.append(dict(command=' '.join(cmd),exit=p.returncode,**totals))
        print(checks[-1],flush=True)
        if p.returncode:print(text[-2400:])
    return checks
if __name__=='__main__':
    import fcntl
    lock=(work/'integration.lock').open('a')
    fcntl.flock(lock,fcntl.LOCK_EX)
    full='--lib' in sys.argv
    if full:
        subprocess.run([sys.executable,'oracle/adapter/overlay.py'],check=True,env=env)
        subprocess.run(['git','init','-q'],cwd=work/'overlay',check=True)
    checks=integration(full)
    sys.exit(int(any(row['exit'] for row in checks)))
