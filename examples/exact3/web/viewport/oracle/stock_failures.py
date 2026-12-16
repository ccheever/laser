"""Run every web target against stock, using an isolated Cargo directory."""
from pathlib import Path
import json,os,shutil
from integration import run_suite

def compare(work):
    target=Path(os.environ.get('VP_STOCK_TARGET',work/'stock'))
    assert target.resolve()!=Path(os.environ['CARGO_TARGET_DIR']).resolve()
    tree=target/'viewport'/'control'
    if not tree.exists():
        shutil.copytree(os.environ['RUST_TREE'],tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    (tree/'target').mkdir(exist_ok=True)
    data=run_suite(tree,work,'stock-web',['exact-static-web'],CARGO_TARGET_DIR=str(target))
    Path('oracle/stock-failures.json').write_text(json.dumps(data,indent=2)+'\n')
    return data

if __name__=='__main__':
    raise SystemExit(compare(Path(os.environ['TMPDIR']))['exit'])
