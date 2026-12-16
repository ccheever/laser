"""Reconstitute exact kmutate edits, including repeated operators on one line.

Use with kmutate --max 100000 --seed 11 output, from the derives directory.
The cache is optional. Its key is the SHA-256 of the changed source file.
"""
import csv
from hashlib import sha256
import os
from pathlib import Path
import random
import runpy
import shutil
import subprocess
import sys
import tempfile

w = Path(os.environ['TMPDIR'])
faults = runpy.run_path(shutil.which('kmutate'))['faults']


def edits(path):
    src = path.read_text()
    raw = faults(src)
    rng = random.Random(11)
    picked = []
    for cls in (1, 2, 3):
        group = [item for item in raw if item[0] == cls]
        rng.shuffle(group)
        picked.extend(group)
    # kmutate's final sort by source line is stable.
    for cls, start, end, rep in sorted(picked, key=lambda f: src.count('\n', 0, f[1])):
        line = src.count('\n', 0, start) + 1
        column = start - src.rfind('\n', 0, start)
        content = (src[:start]+rep+src[end:]).encode()
        yield [path.name, str(line), str(cls), src[start:end].strip(), rep.strip() or '(removed)'], column, content


def survivors(name):
    path = Path(name+'.lsrk')
    with (w/'sweep'/(name+'.tsv')).open() as f:
        rows = list(csv.DictReader(f, delimiter='\t'))
    changes=list(edits(path))
    assert len(changes)==len(rows)
    for (key, column, content), row in zip(changes, rows):
        assert key == list(row.values())[:5], (key, row)
        if row['result'] == 'refused':
            continue
        assert row['result'] == 'SURVIVED', row
        row.update(column=column, sha256=sha256(content).hexdigest())
        yield row, content


def build(path, content, destination):
    destination.mkdir(exist_ok=True, parents=True)
    (destination/'variant.lsrk').write_bytes(content)
    with tempfile.TemporaryDirectory(dir=w) as d:
        folder=Path(d)
        shutil.copyfile('../types.lsrk',folder/'types.lsrk')
        shutil.copyfile('vendor/base/007/text.lsrk',folder/'text.lsrk')
        lines=[]
        for f in sorted(Path.cwd().glob('*.lsrk')):
            lines.extend((content.decode() if f.name==path else f.read_text()).splitlines())
        k=folder/'trial.lsrk'
        k.write_text('\n'.join(sorted(lines,key=lambda s:not s.startswith('from ')))+'\n')
        subprocess.run([os.environ['LASER'],'build',k,'--dev','--lean','--target=wasm32','-o',destination/'trial.wasm'],
                       check=True,stdout=subprocess.DEVNULL)


def injected(name,row,content):
    import refusal
    line=int(row['line'])
    if not (line in refusal.SITES.get(name,[]) or
            name=='graph' and line in (30,57,59,256,258,303) or
            name=='runtime' and line==14 or name=='visit' and (line<=14 or line in (126,127,141)) or
            name=='selection' and 19<=line<=37 or
            name=='leaf' and (line<=36 or 87<=line<=128)):
        return False
    def run(*args,**opts):
        return subprocess.check_output(args,text=True,stderr=subprocess.PIPE,**opts)
    with tempfile.TemporaryDirectory(dir=w) as d:
        folder=Path(d)
        shutil.copyfile('../types.lsrk',folder/'types.lsrk')
        shutil.copyfile('vendor/base/007/text.lsrk',folder/'text.lsrk')
        try:
            assert refusal.exercise(folder,run,{row['file']:content.decode()})==65
        except subprocess.CalledProcessError as err:
            if err.cmd[0]!='node' or not ('ERR_ASSERTION' in err.stderr or 'RuntimeError' in err.stderr):
                print(err.stderr[-800:])
                raise
            return True
    return False


def check(name):
    import re
    out = w/'recheck'
    out.mkdir(exist_ok=True)
    report=out/(name+'.tsv')
    prior={}
    if report.exists():
        with report.open() as f:
            prior={r['sha256']:r['result'] for r in csv.DictReader(f,delimiter='\t')}
    with report.with_suffix('.new').open('w') as f:
        writer=None
        for row,content in survivors(name):
            if writer is None:
                writer=csv.DictWriter(f,fieldnames=list(row),delimiter='\t',lineterminator='\n')
                writer.writeheader()
            if prior.get(row['sha256'],'SURVIVED') not in ('SURVIVED','review-hang'):
                row['result']=prior[row['sha256']]
                writer.writerow(row)
                continue
            directory=w/'saved'/name/row['sha256']
            wasm=directory/'trial.wasm'
            if not wasm.exists():
                build(row['file'],content,directory)
            assert (directory/'variant.lsrk').read_bytes()==content
            try:
                r=subprocess.run(['node','oracle/wasm.mjs',wasm],capture_output=True,text=True,timeout=20)
                if r.returncode:
                    (directory/'refusal.log').write_text(r.stderr)
                    assert 'ERR_ASSERTION' in r.stderr or 'RuntimeError:' in r.stderr, r.stderr[-500:]
                    location=re.search(r'/oracle/(\w+\.mjs:\d+)',r.stderr)
                    row['result']=location[1] if location else 'trap'
                else:
                    assert int(r.stdout)>13000
                    if injected(name,row,content):row['result']='refusal.mjs'
            except subprocess.TimeoutExpired:
                # The first selected id above reached[0] cannot advance.
                # Never count an unrelated timeout as a test refusal.
                if (name,row['line'],int(row['column']),row['was'],row['became'])==('selection','102',54,'1','0'):
                    assert 'reached[next]<id: next+=0' in content.decode()
                    row['result']='tables.mjs:indices (non-advancing cursor, 20s)'
                else:
                    row['result']='review-hang'
            writer.writerow(row)
            f.flush()
    report.with_suffix('.new').replace(report)
    print(name,'rechecked',flush=True)


if __name__=='__main__':
    for name in sys.argv[1:]:
        check(name)
