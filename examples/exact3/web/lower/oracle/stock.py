"""Stock controls share Cargo output but no adapted source or link flags."""
import os,sys,subprocess,re
from pathlib import Path

def stock(work,rust,clean):
    root=work/'stock'
    if not root.exists():
        import shutil
        shutil.copytree(rust,root,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    (root/'target').mkdir(exist_ok=True)
    runner=[sys.executable,'-B',str(Path('../oracle/offline.py').resolve())] if sys.platform=='linux' else []
    env=dict(os.environ,NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"',RUST_TEST_THREADS='2')
    command=runner+['cargo','test','--offline','--locked','--no-fail-fast','-p','exact-web-routes-check']
    log=work/'routes-stock.log'
    with log.open('w') as f:
        p=subprocess.run(command,cwd=root,env=env,stdout=f,stderr=subprocess.STDOUT)
    output=log.read_text()
    detail=re.sub(r'(?m)^test [^\n]+ \.\.\. (?:ok|ignored[^\n]*)\n','',output)
    Path('oracle/routes-stock.txt').write_text(clean(detail))
    return dict(command=clean(' '.join(command)),exit=p.returncode,
                summaries=re.findall('test result: [^\n]*',output),
                failures=re.findall(r'(?m)^test (.+) \.\.\. FAILED$',output))

if __name__=='__main__':
    import json
    work=Path(os.environ['TMPDIR'])
    def clean(s):
        return s.replace(str(work),'$TMPDIR').replace(str(Path.cwd().parent),'$WEB').replace(os.environ['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR').replace(os.environ['HOME'],'$HOME')
    control=stock(work,Path(os.environ['RUST_TREE']),clean)
    Path('oracle/stock.json').write_text(json.dumps(control,indent=2)+'\n')
    print(control)
