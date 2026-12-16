"""Replay only relevant Rust vectors first. Verify cached samples by content."""
import csv
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

here = Path(__file__).resolve().parent
group = here.parent
root = group.parent
sys.path.insert(0, str(root/'oracle'))
from group import source

TABLES = {
    'faults': ('tag',),
    'catalog': ('diagnostic',),
    'looks': ('place','list','equal'),
    'refusal': ('diagnostic','receipt','names','formats'),
    'view': ('camera','seeded','bad_lens','point'),
    'project': ('point',),
    'mirrored': ('flip',),
}
GUARDS = {
    'faults': ('values_mask_words',),
    'view': ('view_guards','values_invalid_tags'),
    'project': ('view_guards','values_invalid_tags'),
    'refusal': ('values_layout_boundaries','values_receipt_limits'),
    'catalog': ('values_layout_boundaries','values_receipt_limits'),
}


def tests(stem=None):
    rows = {}
    for line in (here/'vectors.txt').read_text().splitlines():
        table,*words = line.split()
        if stem and table not in TABLES[stem]:
            continue
        rows.setdefault(table,[]).append(b''.join(int(x).to_bytes(4,'little') for x in words))
    assert rows and (not stem or set(rows)==set(TABLES[stem]))
    replay = (here/'replay.lsrk').read_text()
    if stem:
        def select(m):
            return m[0] if m[1] in GUARDS.get(stem,()) else ''
        replay = re.sub(r'^pub fn test_rc_(\w+)\(\).*\n(?:\t.*\n)+',select,replay,flags=re.M)
    chunks = [source(group),'\n',replay]
    for name,table in rows.items():
        for start in range(0,len(table),96):
            literal = ''.join('\\x%02x'%x for x in b''.join(table[start:start+96]))
            chunks.append(f'\npub fn test_rc_{name}_{start}() -> bool:\n\tfacets no_gc, fuel\n\treturn rc_replay_{name}(b"{literal}")\n')
    return ''.join(chunks)


def run(stem):
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
        suite = tests(stem)
        (Path(tmp)/'tests.lsrk').write_text(suite)
        subprocess.run([os.environ['LASER'],'build','tests.lsrk','--release','--lean',
                        '--target=wasm32','-o','tests.wasm'],cwd=tmp,check=True)
        result = subprocess.check_output(['node',root/'oracle/schedule/wasm.js'],cwd=tmp)
        assert int(result)==suite.count('pub fn test_rc_')>0


def digest(content):
    return hashlib.sha256(content).hexdigest()


def identity():
    inputs = [here/'sweep.py',group/'sources.order',root/'oracle/schedule/wasm.js']
    inputs.extend(root/'oracle'/name for name in ('group.py','providers.py','join.py','test_report.py'))
    for directory in [root/'vendor',group/'vendor']:
        inputs.extend(sorted(directory.rglob('*.lsrk')))
    files = {str(path.relative_to(root)):digest(path.read_bytes()) for path in inputs}
    return dict(compiler=os.environ.get('K_PIN') or os.environ['LASER_PIN'],
                unit=digest(source(group).encode()),tests=digest(tests().encode()),
                vectors=digest((here/'vectors.txt').read_bytes()),replay=digest((here/'replay.lsrk').read_bytes()),
                dependencies=files,
                files={name+'.lsrk':dict(sha256=digest((group/(name+'.lsrk')).read_bytes()),
                                       fast=digest(tests(name).encode())) for name in TABLES})


def validate():
    report = json.loads((here/'sweeps.json').read_text())
    expected = identity()
    for key,value in expected.items():
        assert report[key]==value, 'Refresh mutation evidence for '+key
    with (here/'kmutate.tsv').open() as stream:
        edits = list(csv.DictReader(stream,delimiter='\t'))
    assert digest((here/'kmutate.tsv').read_bytes())==report['sample_sha256']
    with (group/'mutation-survivors.tsv').open() as stream:
        equivalent = list(csv.DictReader(stream,delimiter='\t'))
    assert equivalent==[row for row in edits if row['result']=='SURVIVED']
    for row in edits:
        assert row['result'] in ('refused','SURVIVED')
        assert row['was'] in (root/row['file']).read_text().splitlines()[int(row['line'])-1]
        assert row['result']=='refused' or row['reason'] not in ('','-')
    counts={}
    for filename in expected['files']:
        rows = [e for e in edits if e['file']=='values/'+filename]
        assert 0<len(rows)<=40
        counts[filename]=dict(sample=len(rows),refused=sum(r['result']=='refused' for r in rows))
    assert counts==report['counts'] and sum(v['sample'] for v in counts.values())==len(edits)
    print('Verified',len(edits),'sampled edits across',len(counts),'files',flush=True)


if __name__=='__main__':
    if sys.argv[1]=='verify':
        validate()
    elif sys.argv[1]=='fast':
        run(sys.argv[2])
    else:
        assert sys.argv[1]=='full'
        run(None)
