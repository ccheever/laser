"""Replay surviving kmutate edits against the expanded tests on a fresh copy."""
import csv, json, os, re, shutil, subprocess, tempfile
from pathlib import Path

def read(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter='\t',quoting=csv.QUOTE_NONE))

def key(row):
    return [row[k] for k in ('file','line','was','became')]

def replay(directory):
    return subprocess.run(['bash','check.sh','fault'],cwd=directory,
                          text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)

root=Path('oracle/steer')
known=[key(row) for row in read(Path('mutation-survivors.tsv'))]
report=[]
with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
    copy=Path(tmp)/'process'
    shutil.copytree('.',copy)
    control=replay(copy)
    if control.returncode: raise RuntimeError(control.stdout)
    for path in sorted(root.glob('*.tsv')):
        for row in read(path):
            if row['result']!='SURVIVED': continue
            name,line,old,new=key(row)
            if key(row) in known:
                report.append([name,line,old,new,'equivalent'])
                continue
            data=Path(name).read_text()
            lines=data.splitlines(keepends=True)
            i=int(line)-1
            original=lines[i]
            assert original.strip()==row['source'] and old in original, row
            # kmutate does not record which occurrence of a repeated
            # operator was changed. Check each occurrence separately.
            pattern=r'\b'+old+r'\b' if old in ('and','or') else re.escape(old)
            for match in re.finditer(pattern,original):
                lines[i]=original[:match.start()]+new+original[match.end():]
                (copy/name).write_text(''.join(lines))
                changed=replay(copy)
                (copy/name).write_text(data)
                if not changed.returncode: raise RuntimeError('survived '+str(row))
                if '"failed":' not in changed.stdout or '"ok":false' not in changed.stdout.replace(' ',''):
                    print(changed.stdout[-1400:],flush=True)
                    raise RuntimeError('inconclusive '+str(row))
                report.append([name,line,old,new,'refused',match.start()+1])
                print(report[-1],flush=True)
(root/'recheck.json').write_text(json.dumps(dict(control=json.loads(control.stdout),survivors=report),indent=2)+'\n')
