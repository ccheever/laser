"""Reproduce the control on a fresh copy of the pin with the same app index."""
import hashlib, json, os, re, shutil, subprocess
from pathlib import Path
from check import clean, evidence, work, run
from tree import tree, restore
from adapter.link import summarize

def stock():
    restore()
    env=dict(os.environ,RUST_TEST_THREADS='2',
        NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"')
    if not (tree/'.git').exists():
        run('git','init','-q',cwd=tree)
        run('git','add','-f','--','apps',cwd=tree)
    result={'pin':evidence['rust_pin'],'rustc':run('rustc','--version').strip()}
    for name in ['exact-static-web','exact-web-routes-check']:
        args=['cargo','test','--offline','--locked','--no-fail-fast','-p',name]
        path=work/('stock-'+name+'.log')
        with path.open('w') as f:
            p=subprocess.run(args,cwd=tree,env=env,stdout=f,stderr=subprocess.STDOUT)
        rows=summarize(path.read_text())
        result[name]=dict(command=' '.join(args),exit=p.returncode,**rows)
        print(name,rows,flush=True)
        Path('stock.json').write_text(json.dumps(result,indent=2)+'\n')
    return any(result[k]['exit'] for k in ('exact-static-web','exact-web-routes-check'))
if __name__=='__main__':
    raise SystemExit(stock())
