"""Control on a separate copy of the pin with the same app index."""
import json, os, shutil, subprocess
from pathlib import Path
from check import clean, evidence, work, run
from adapter.link import summarize

def stock():
    env=dict(os.environ,CARGO_TARGET_DIR=str(work/'stock-target'),RUST_TEST_THREADS='2',
        NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"')
    tree=work/'stock'
    if not tree.exists():
        shutil.copytree(os.environ['RUST_TREE'],tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    # The dependent writes two JSON reports here even with CARGO_TARGET_DIR set.
    (tree/'target').mkdir(exist_ok=True)
    if not (tree/'.git').exists():
        run('git','init','-q',cwd=tree)
        run('git','add','-f','--','apps',cwd=tree)
    # Archive timestamps may predate a previous probe binary in this target.
    (tree/'web/src/lib.rs').touch()
    result={'pin':evidence['rust_pin'],'rustc':run('rustc','--version').strip()}
    for name in ['exact-static-web','exact-web-routes-check']:
        args=['cargo','test','--offline','--locked','--no-fail-fast','-p',name]
        path=work/('stock-'+name+'.log')
        with path.open('w') as f:
            p=subprocess.run(args,cwd=tree,env=env,stdout=f,stderr=subprocess.STDOUT)
        text=path.read_text()
        assert 'history_probe' not in text and 'history_ffi' not in text
        rows=summarize(text)
        result[name]=dict(command=' '.join(args),exit=p.returncode,**rows)
        if p.returncode:
            f=Path('oracle')/('stock-'+name+'.log.txt')
            details='\n'.join(s for s in text.splitlines() if not (s.startswith('test ') and (' ... ok' in s or ' ... ignored' in s)) and not s.startswith('   Compiling'))
            f.write_text(clean(details)+'\n')
            result[name]['diagnostics']=str(f)
        print(name,rows,flush=True)
        Path('stock.json').write_text(json.dumps(result,indent=2)+'\n')
    return any(result[k]['exit'] for k in ('exact-static-web','exact-web-routes-check'))
if __name__=='__main__':
    raise SystemExit(stock())
