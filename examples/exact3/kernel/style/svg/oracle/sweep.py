"""Bind the four value-module sweeps to the exact final K and replay."""
from collections import Counter
import csv
import json
import os
from pathlib import Path
import shlex
import subprocess
import tempfile

import run as group
import faults

here = group.here
target = here / 'sweep.json'
names = ('origin_value', 'filter_text', 'paint_value', 'geometry')
survivors = {
    'origin_value': [('16', '>', '>='), ('16', '9', '8')],
    'filter_text': [],
    'paint_value': [('41', '0', '1')] * 2,
    'geometry': [('39', 'v.key==0', 'false')],
}

def inputs(body, fixture):
    key = faults.fingerprint(body, fixture)
    key['sweep'] = faults.sha(Path(__file__).read_bytes())
    return key

def verify(data):
    summary = {}
    for name in names:
        assert data['files'][name]['exit'] == int(bool(survivors[name]))
        rows = data['files'][name]['results']
        source = (here.parent / (name+'.lsrk')).read_text().splitlines()
        assert len(rows) == (37 if name == 'origin_value' else 40)
        left = []
        for line, kind, before, after, status, seconds, original in rows:
            assert original == source[int(line)-1].strip()
            assert status in ('refused','SURVIVED')
            if status == 'SURVIVED':
                left.append((line, before, after))
        assert Counter(left) == Counter(survivors[name]), (name, left)
        summary[name] = dict(tried=len(rows), refused=len(rows)-len(left), equivalent=len(left))
    return summary

def audit(body, fixture):
    saved = json.loads(target.read_text())
    if saved['inputs'] != inputs(body, fixture):
        # The independent seeded suite is always checked on the current inputs.
        print('Historical kmutate results only. Run python3 -B svg/oracle/sweep.py from style to refresh.')
        return dict(current=False)
    return dict(current=True, files=verify(saved))

def run():
    key = inputs(group.code(),group.tests())
    data = dict(inputs=key, files={})
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
        for name in names:
            cmd = ['kmutate','svg/'+name+'.lsrk','--root','.','--max','40','--jobs','2',
                   '--fast','python3 -B svg/oracle/fast.py '+name,'--run','python3 -B svg/oracle/run.py']
            path = Path(tmp)/(name+'.tsv')
            result = subprocess.run([*cmd,'--out',path])
            # kmutate exits 1 on any survivor. Check every individual
            # change against the documented equivalences below.
            assert result.returncode == int(bool(survivors[name])), (name, result.returncode)
            with path.open() as stream:
                rows = list(csv.reader(stream, delimiter='\t'))[1:]
            assert all(row[0] == cmd[1] for row in rows)
            data['files'][name] = dict(command=shlex.join(cmd), exit=result.returncode, results=[row[1:] for row in rows])
            Path(os.environ['CARGO_TARGET_DIR'],'svg-sweep.json').write_text(json.dumps(data,indent=2)+'\n')
    assert key == inputs(group.code(),group.tests())
    print(verify(data))
    target.write_text(json.dumps(data,indent=2)+'\n')

if __name__ == '__main__':
    run()
