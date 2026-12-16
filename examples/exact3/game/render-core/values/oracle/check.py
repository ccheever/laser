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
    """Validate every ledger against the pin before the parent's manifest check."""
    with (root/'inventory.csv').open() as stream:
        inventory = {row['rust_path']: row for row in csv.DictReader(stream)}
    seen = set()
    for owner in sorted({row['group'] for row in inventory.values()}):
        relative = Path('coverage.csv') if owner=='schedule' else Path(owner)/'coverage.csv'
        with (root/relative).open() as stream:
            rows = list(csv.DictReader(stream))
        converted = 0
        for row in rows:
            name = row['rust_path']
            expected = inventory[name]
            assert name not in seen and expected['group']==owner, name
            seen.add(name)
            assert row['kind']==expected['kind'], name
            data = (rust/name).read_bytes()
            lines = data.count(b'\n')
            counts = {lines, len(data.split(b'\n'))}
            assert int(expected['rust_lines']) in counts, name
            assert int(row['rust_lines']) in counts, name
            if owner==group.name:
                assert int(row['rust_lines'])==lines, name
                assert (row['status']=='replayed')==(row['kind']=='test'), name
            if row['rust_lines']!=expected['rust_lines']:
                row['rust_lines'] = expected['rust_lines']
                converted += 1
        if converted:
            # Never alter a checkout or change the status, rung or path.
            with (staged.parent/relative).open('w', newline='') as stream:
                out = csv.DictWriter(stream,rows[0].keys(),lineterminator='\n')
                out.writeheader()
                out.writerows(rows)
            print('Staged',converted,'line counts for',owner,flush=True)
    assert seen==inventory.keys(), inventory.keys()-seen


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
