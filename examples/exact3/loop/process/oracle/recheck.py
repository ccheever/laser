"""Replay surviving kmutate edits against the expanded tests on a fresh copy."""
import csv, json, os, re, shutil, subprocess, sys, tempfile
from pathlib import Path

def read(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter='\t',quoting=csv.QUOTE_NONE))

def key(row):
    return [row[k] for k in ('file','line','was','became')]

def replay(directory):
    return subprocess.run(['bash','check.sh','fault'],cwd=directory,
                          text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)

if not __debug__ or sys.argv[1:] not in ([],['steer'],['audit'],['update6'],['update7'],['update7-output']):
    raise RuntimeError('Usage: python3 oracle/recheck.py [steer|audit|update6|update7|update7-output]')
root=Path('oracle')/(sys.argv[1] if len(sys.argv)>1 else 'audit')
samples=sorted(root.glob('*.tsv'))
assert samples

known=[key(row) for row in read(Path('mutation-survivors.tsv'))]
report=[]
with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
    copy=Path(tmp)/'process'
    shutil.copy('../types.lsrk',tmp)
    (Path(tmp)/'shared').mkdir()
    shutil.copy('../shared/process_output.lsrk',Path(tmp)/'shared')
    shutil.copytree('.',copy)
    control=replay(copy)
    if control.returncode: raise RuntimeError(control.stdout)
    for path in samples:
        for row in read(path):
            if row['result']!='SURVIVED': continue
            name,line,old,new=key(row)
            if key(row) in known:
                report.append([name,line,old,new,'equivalent'])
                continue
            name=name.removeprefix('process/')
            data=Path(name).read_text()
            lines=data.splitlines(keepends=True)
            i=int(line)-1
            if lines[i].strip()!=row['source']:
                # Added holder path handling moved some previous samples.
                i,=[j for j,text in enumerate(lines) if text.strip()==row['source']]
            original=lines[i]
            assert original.strip()==row['source'] and old in original, row
            # An equivalence recorded at the line where this source sits now.
            if [row['file'],str(i+1),old,new] in known:
                report.append([name,str(i+1),old,new,'equivalent'])
                continue
            # kmutate does not record which occurrence of a repeated
            # operator was changed. Check each occurrence separately.
            pattern=r'\b'+old+r'\b' if old in ('and','or') else re.escape(old)
            for match in re.finditer(pattern,original):
                lines[i]=original[:match.start()]+new+original[match.end():]
                (copy/name).write_text(''.join(lines))
                changed=replay(copy)
                (copy/name).write_text(data)
                if not changed.returncode: raise RuntimeError('survived '+str(row))
                try:
                    result,_=json.JSONDecoder().raw_decode(changed.stdout)
                    assert not result['ok'] and result['failed']>0 and len(result['arms'])==3
                except (ValueError,KeyError,AssertionError):
                    print(changed.stdout[-1400:],flush=True)
                    raise RuntimeError('inconclusive '+str(row))
                report.append([name,line,old,new,'refused',match.start()+1,
                               [f['test'] for f in result['failures']]])
                print(report[-1],flush=True)
import sweeps
(root/'recheck.json').write_text(json.dumps(dict(k_pin=os.environ.get('K_PIN'),inputs=sweeps.inputs(),control=json.loads(control.stdout),survivors=report),indent=2)+'\n')
