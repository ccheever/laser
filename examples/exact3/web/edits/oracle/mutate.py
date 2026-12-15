"""Reproducible first sample on every owned implementation file."""
import csv
import os
import subprocess
from pathlib import Path
from join import root


def sample(work, files=None):
    env = dict(os.environ, WEB_TYPES=str(root.parent/'types.lsrk'))
    report = {}
    for path in sorted(root.glob('*.lsrk')):
        name = path.stem
        n = 40 if name == 'paint_ranges' else 5
        run = './check.sh shifts' if name == 'paint_ranges' else './check.sh replay'
        output = work/(name+'.tsv')
        command = ['kmutate', path.name, '--root', '.', *(['--max', str(n)] if n!=40 else []),
                   '--run', run, '--out', output.name]
        if files is None or name in files:
            subprocess.run([*command[:-1], str(output)], cwd=root, env=env, check=True)
        with output.open() as f:
            rows = list(csv.DictReader(f, delimiter='\t'))
        assert len(rows) == n and all(r['file'] == path.name for r in rows)
        refused = sum(r['result'] == 'refused' for r in rows)
        print(name, refused, 'refused of', n, flush=True)
        report[name] = dict(command=' '.join(command[:-3])+" '"+run+"' --out "+output.name,
                            tried=n, refused=refused)
        folder = root/'oracle/mutations'
        folder.mkdir(exist_ok=True)
        (folder/output.name).write_bytes(output.read_bytes())
    return report
