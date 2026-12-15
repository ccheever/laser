"""Repeat every first integrated web failure on a stock build in scratch."""
from pathlib import Path
import json,os,re,shutil
from integration import run_suite

def compare(work):
    tree=work/'control'
    if not tree.exists():
        shutil.copytree(os.environ['RUST_TREE'],tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    (tree/'target').mkdir(exist_ok=True)
    (tree/'web/build.rs').touch()
    original=Path('oracle/failures/first-web.txt').read_text()
    targets=re.findall(r'(?m)^ +Running tests/(.*?).rs \(',original)
    cases=re.findall(r'(?m)^---- (.+?) stdout ----$',original)
    assert targets and cases
    args=['exact-static-web']
    for name in targets: args.extend(['--test',name])
    args.extend(['--','--exact',*cases])
    data=run_suite(tree,work,'stock-failed-cases',args)
    data['cases']=len(cases)
    data['did_not_fail_on_stock']=sorted(set(cases)-set(data['failed_tests']))
    assert len(cases)==len(set(cases))
    data['all_ran']=data['passed']+data['failed']==len(cases)
    return data

if __name__=='__main__':
    target=Path(os.environ.get('VP_STOCK_TARGET',Path(os.environ['TMPDIR'])/'stock'))
    assert target.resolve()!=Path(os.environ['CARGO_TARGET_DIR']).resolve()
    work=target/'viewport'
    work.mkdir(parents=True,exist_ok=True)
    os.environ['CARGO_TARGET_DIR']=str(target)
    data=compare(work)
    Path('oracle/stock-failures.json').write_text(json.dumps(data,indent=2)+'\n')
    raise SystemExit(data['exit'] or int(not data['all_ran']))
