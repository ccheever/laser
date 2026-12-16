"""Keep the checkout read-only, including when the reference or a check fails."""
import csv
import json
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
    conversions = {}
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
            counts = {lines, lines+int(data.endswith(b'\n'))}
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
            conversions[owner] = converted
            print('Staged',converted,'line counts for',owner,flush=True)
    assert seen==inventory.keys(), inventory.keys()-seen
    return conversions


def verify_limits(staged):
    """Relate the Rust-harvested vectors to the actual K and host capacities."""
    import ast
    import re
    templates = [ast.literal_eval(literal) for literal in
                 re.findall(r'src: (b".*")\)', (staged/'catalog.lsrk').read_text())]
    sizes = {}
    for line in (staged/'oracle/vectors.txt').read_text().splitlines():
        if line.startswith('diagnostic '):
            row = list(map(int,line.split()[1:]))
            size = row[2+3*row[1]]
            assert len(row)==3+3*row[1]+size
            sizes[row[0]] = max(sizes.get(row[0],0),size)
    assert set(sizes)==set(range(len(templates)))
    capacity = int(re.search(r'let mut buf = \[0; (\d+)\];',
                    (staged/'oracle/adapter/refusal.rs').read_text().split('fn resolve(',1)[1])[1])
    longest = max(sizes,key=lambda i:len(templates[i]))
    assert max(sizes.values())<=capacity
    return dict(declarations=len(templates),longest_template=len(templates[longest]),
                code=templates[longest][:5].decode(),rendered=sizes[longest],
                max_rendered=max(sizes.values()),capacity=capacity)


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
        converted = stage_ledger(staged,reference)
        if mode=='check':
            import sweep
            sweep.validate()
            os.environ['VALUES_SEED_COMMAND']=str(work/'seed-command.txt')
        subprocess.run([sys.executable,'../oracle/group.py',mode],cwd=staged,check=True)
        if mode=='check':
            evidence = staged/'evidence.json'
            data = json.loads(evidence.read_text())
            receipt = group/'oracle/sweeps.json'
            sample = json.loads(receipt.read_text())
            assert sample['unit']==data['source_sha256']
            data['ledger_conversions'] = converted
            data['rungs']['2']['sweeps'] = dict(counts=sample['counts'],
                receipt_sha256=sweep.digest(receipt.read_bytes()))
            data['rungs']['2']['seeded_reference'] = (work/'seed-command.txt').read_text()
            data['rungs']['2']['receipt_limits'] = verify_limits(staged)
            evidence.write_text(json.dumps(data,indent=2)+'\n')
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
