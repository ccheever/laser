"""Control on a separate copy of the pin with the same app index."""
import json, os, shutil, subprocess
from pathlib import Path
from check import evidence, work, run
from adapter.link import summarize

def stock():
    env=dict(os.environ,RUST_TEST_THREADS='2',
        NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"')
    tree=work/'stock'
    if not tree.exists():
        shutil.copytree(os.environ['RUST_TREE'],tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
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
        print(name,rows,flush=True)
        Path('stock.json').write_text(json.dumps(result,indent=2)+'\n')
    return any(result[k]['exit'] for k in ('exact-static-web','exact-web-routes-check'))
if __name__=='__main__':
    raise SystemExit(stock())
