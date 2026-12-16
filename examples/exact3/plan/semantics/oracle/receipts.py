"""Reuse only mutation campaigns with the same source, test inputs and receipt."""
from pathlib import Path
import hashlib
import json
import shutil

oracle = Path(__file__).resolve().parent
root = oracle.parent
directory = oracle/'mutations'

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def inputs(name):
    group = Path(name).stem
    suite = {'sources':'words','base':'validation','validate':'validation',
             'topology':'validation','design':'edits','lookups':'edits'}.get(group,group)
    files = [root/name]
    if suite!='publication':
        files.append(oracle/(suite+'.txt.gz'))
    if suite=='edits':
        files.append(oracle/'state.lsrk')
    for stem in sorted({suite,group}):
        guard=oracle/('guard_'+stem+'.lsrk')
        if guard.is_file():
            files.append(guard)
    return {str(path.relative_to(root)):digest(path) for path in files}

def seed(work, run, pin):
    prior = json.loads((directory/'manifest.json').read_text())
    dest = work/'mutations'
    dest.mkdir()
    live = []
    records = {}
    for name in (root/'order').read_text().split():
        receipt = directory/Path(name).with_suffix('.tsv')
        old = prior.get(name,{})
        files = inputs(name)
        if files==old.get('inputs') and receipt.is_file() and digest(receipt)==old['sha256']:
            shutil.copyfile(receipt,dest/receipt.name)
            records[name] = dict(compiler_pin=old['compiler_pin'],retained=True)
        else:
            live.append(name)
            records[name] = dict(compiler_pin=pin,retained=False)
    if live:
        run(2,'python3',oracle/'mutate.py',dest,*live)
    return records
