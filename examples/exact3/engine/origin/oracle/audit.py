"""Replay kmutate's default sample for each implementation using the committed oracle."""
from pathlib import Path
import csv, hashlib, json, os, subprocess
from fault import program

manifest=Path('oracle/mutation-inputs.json')

def inputs(module):
    src,tests=program(module)
    pin=os.environ['LASER_PIN']
    joined=hashlib.sha256(b'\0'.join([pin.encode(),src.encode(),tests.encode()])).hexdigest()
    digest=hashlib.sha256(Path(module+'.lsrk').read_bytes()+b'\0'+tests.encode()).hexdigest()
    scripts=['fault.py','replay.py','fast.py']
    if module in ('lib','links','catalog'):
        scripts.append('vectors.py')
    runner=hashlib.sha256(b'\0'.join(Path('oracle',p).read_bytes() for p in scripts)).hexdigest()
    return dict(pin=pin,joined=joined,sha256=digest,runner=runner)

def sample_inputs(current):
    # The actual K passed to laser test includes the shared code and generated tests.
    return {k:current[k] for k in ('sha256','pin','joined')}

def intact(record,current,prior):
    if not prior or not record or record['verified']!=current:
        return False
    sample=record['sample']
    return (sample['sha256']==current['sha256']
            and all(r['pin']==sample['pin'] and r['sha256']==sample['sha256'] for r in prior)
            and record['results']==results_hash(sample,prior))

def reusable(record,current,prior):
    return intact(record,current,prior) and record['sample']==sample_inputs(current)

def historical(record,current,prior):
    # The steering retains unchanged earlier samples as history only.
    return (intact(record,current,prior) and record['sample']['pin']!=current['pin']
            and record.get('archived_pin')==record['sample']['pin'])

def results_hash(sample,rows):
    return hashlib.sha256(json.dumps([sample,rows],sort_keys=True).encode()).hexdigest()

def previous():
    with Path('oracle/mutation-results.tsv').open() as f:
        return list(csv.DictReader(f,delimiter='\t'))


def audit(directory, verify_only=False):
    directory.mkdir(exist_ok=True,parents=True)
    modules=sorted(p.stem for p in Path('.').glob('*.lsrk') if p.stem!='types')
    saved=previous()
    records=json.loads(manifest.read_text())
    if verify_only:
        assert set(modules)==set(records)=={Path(r['file']).stem for r in saved}
    rows=[]
    archived=[]
    for module in modules:
        report=directory/(module+'.tsv')
        current=inputs(module)
        prior=[r for r in saved if r['file']==module+'.lsrk']
        if reusable(records.get(module),current,prior):
            rows.extend(prior)
            continue
        if historical(records.get(module),current,prior):
            archived.extend(prior)
            rows.extend(prior)
            continue
        if verify_only:
            raise ValueError(f'{module} mutation inputs or results changed. Run ./check.sh mutate')
        report.unlink(missing_ok=True)
        result=subprocess.run(['kmutate',module+'.lsrk','--root','.',
                '--max','40','--jobs','2','--fast','python3 oracle/fast.py '+module,
                '--run','python3 oracle/fault.py '+module,'--out',report])
        if result.returncode not in (0,1): result.check_returncode()
        with report.open() as f:
            faults=list(csv.DictReader(f,delimiter='\t'))
        assert faults and all(f['file']==module+'.lsrk' for f in faults),module
        for fault in faults:
            fault.update(pin=current['pin'],sha256=current['sha256'])
        records[module]=dict(verified=current,sample=sample_inputs(current),results=results_hash(sample_inputs(current),faults))
        rows.extend(faults)
    survivors={(f['file'],f['line'],f['was'],f['became']) for f in rows if f['result']=='SURVIVED'}
    with Path('mutation-survivors.tsv').open() as f:
        explained={(r['file'],r['line'],r['was'],r['became']) for r in csv.DictReader(f,delimiter='\t') if r['reason']}
    assert survivors==explained,(survivors,explained)
    assert all(f['result'] in ('refused','SURVIVED') for f in rows)
    (directory/manifest.name).write_text(json.dumps({m:records[m] for m in modules},indent=2,sort_keys=True)+'\n')
    with (directory/'mutation-results.tsv').open('w') as f:
        w=csv.DictWriter(f,list(rows[0]),delimiter='\t',lineterminator='\n')
        w.writeheader()
        w.writerows(rows)
    for label,group in [('current',[r for r in rows if r not in archived]),('historical',archived)]:
        if group:
            print(label,sorted({r['pin'] for r in group}),len(group),'faults,',
                  sum(r['result']=='refused' for r in group),'refused,',
                  sum(r['result']=='SURVIVED' for r in group),'equivalent')

if __name__=='__main__':
    audit(Path(os.environ['TMPDIR'])/'mutations')
