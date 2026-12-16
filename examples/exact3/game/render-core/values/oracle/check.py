"""Keep the checkout read-only, including when the reference or a check fails."""
import csv
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

group = Path(__file__).resolve().parents[1]
root = group.parent
target = Path(os.environ['CARGO_TARGET_DIR']).resolve()
sys.path.insert(0, str(root/'oracle'))


def stage_ledger(staged, rust):
    # The lead currently counts the empty line after a trailing newline.
    # Verify both conventions against Rust before calling the shared join.
    with (root/'inventory.csv').open() as stream:
        inventory = {r['rust_path']: r for r in csv.DictReader(stream) if r['group']==group.name}
    with (group/'coverage.csv').open() as stream:
        rows = list(csv.DictReader(stream))
    assert len(rows)==len(inventory) and {r['rust_path'] for r in rows}==set(inventory)
    for row in rows:
        name = row['rust_path']
        data = (rust/name).read_bytes()
        lines = data.count(b'\n')
        expected = inventory[name]
        assert int(row['rust_lines'])==lines and row['kind']==expected['kind'], name
        assert (row['status']=='replayed')==(row['kind']=='test'), name
        assert int(expected['rust_lines']) in (lines,len(data.split(b'\n'))), name
        row['rust_lines'] = expected['rust_lines']
    with (staged/'coverage.csv').open('w', newline='') as stream:
        out = csv.DictWriter(stream,rows[0].keys(),lineterminator='\n')
        out.writeheader()
        out.writerows(rows)


def build(work):
    # Use the parent's exact transitive source without its Rust driver.
    from group import source
    (work/'unit.lsrk').write_text(source(group))
    for arch,path in [('native64','unit'),('wasm32','unit.wasm')]:
        args = ['-o',path] if arch=='wasm32' else ['--static-lib','libunit.a','--emit-abi','abi']
        subprocess.run([os.environ['LASER'],'build','unit.lsrk','--release','--lean',
                        '--target='+arch,*args],cwd=work,check=True)


if __name__=='__main__':
    mode=sys.argv[1]
    work=Path(tempfile.mkdtemp(prefix='values-run.',dir=target))
    print('Values output in',work,flush=True)
    if mode=='build':
        build(work)
    else:
        reference=Path(os.environ['RUST_TREE']).resolve()
        os.environ['RUST_TREE']=str(reference)
        staged=work/'render-core'/'values'
        shutil.copytree(root,staged.parent)
        stage_ledger(staged,reference)
        subprocess.run([sys.executable,'../oracle/group.py',mode],cwd=staged,check=True)
        if mode=='check':
            if os.getenv('RC_JOIN_CHECK')=='1':
                # The parent consumes this in its own disposable target tree.
                assert group.is_relative_to(target) and not any((p/'.git').exists() for p in group.parents
                    if p.is_relative_to(target))
                shutil.copyfile(staged/'evidence.json',group/'evidence.json')
            else:
                subprocess.run([sys.executable,'oracle/integration.py'],cwd=staged,check=True)
            print('Evidence in',staged/'evidence.json',flush=True)
        if mode=='record':
            print('Vectors in',staged/'oracle/vectors.txt',flush=True)
