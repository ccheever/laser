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
        totals=dict(zip(('passed','failed','ignored'),map(sum,zip(*(map(int,c) for c in counts)))))
        checks.append(dict(command=' '.join(cmd),exit=p.returncode,**totals))
        print(checks[-1],flush=True)
        if p.returncode:print(text[-2400:])
    return checks
if __name__=='__main__':
    checks=integration('--lib' in sys.argv)
    sys.exit(int(any(row['exit'] for row in checks)))
