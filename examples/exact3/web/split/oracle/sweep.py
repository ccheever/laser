"""Carry measurements forward only for unchanged files and their own cases."""
from pathlib import Path
import csv,hashlib,json,os,sys
import fingerprint

records=Path('oracle/retained.json')

def plan():
    saved=json.loads(records.read_text())
    current=fingerprint.sample()
    keep={}
    for p in sorted(Path('.').glob('*.lsrk')):
        record=saved['samples'].get(p.name)
        if record and saved['manifest']==current and record['signature']==fingerprint.active(p,current):
            keep[p.name]=record
            continue
        # The coordinator explicitly preserves earlier measurements on
        # untouched rows at their original pins. Never credit these as new
        # sweeps or treat the older pin as current compiler evidence.
        prior=saved['archive'].get(p.name)
        if prior and prior['inputs']==fingerprint.inputs(p):
            keep[p.name]=dict(prior,historical=True)
    fresh=[p.stem for p in sorted(Path('.').glob('*.lsrk')) if p.name not in keep]
    return keep,fresh

def record(stems,folder):
    current=fingerprint.sample()
    saved=json.loads(records.read_text())
    if current!=saved.get('manifest'):
        saved.update(manifest=current,samples={})
    for stem in stems:
        p=Path(stem+'.lsrk')
        refused,equivalent=sample(stem,folder)
        saved['samples'][p.name]=dict(signature=fingerprint.active(p,current),
            compiler_pin=current['compiler_pin'],inputs=fingerprint.inputs(p),
            results=refused,equivalent=equivalent)
    records.write_text(json.dumps(saved,indent=2)+'\n')

def sample(stem,folder):
    with Path('mutation-survivors.tsv').open() as fp:
        equivalents=list(csv.DictReader(fp,delimiter='\t'))
    survivors=[]
    p=Path(stem+'.lsrk')
    with (folder/(p.stem+'.tsv')).open() as fp:
        rows=list(csv.DictReader(fp,delimiter='\t'))
    source=p.read_text()
    lines=source.splitlines()
    expected=[hashlib.sha256(p.read_bytes()).hexdigest()]
    assert len(rows)==int(os.environ.get("MUTATIONS","40"))>0, (p,len(rows))
    for row in rows:
        assert row['file']==p.name and row['source'].strip()==lines[int(row['line'])-1].strip()
        if row['result']=='refused': continue
        assert row['result']=='SURVIVED',row
        matches=[e for e in equivalents if all(e[k]==row[k] for k in ('file','line','was','became'))
                 and e['sha256']==hashlib.sha256(p.read_bytes()).hexdigest() and e['reason']]
        assert len(matches)==1 and matches[0] not in survivors,row
        before,after=matches[0]['change'].split(' to ')
        assert source.count(before)==1 and before in row['source']
        expected.append(hashlib.sha256(source.replace(before,after).encode()).hexdigest())
        survivors.extend(matches)
    passes=(folder/(p.stem+'.passed')).read_text().splitlines()
    assert sorted(expected)==sorted(r.split()[0] for r in passes),(p,passes)
    refused=[[int(r['line']),r['was'],r['became']] for r in rows if r['result']=='refused']
    return refused,survivors

if __name__=='__main__':
    # kmutate exits nonzero on any survivor. Accept that exit only when
    # the entire sample and every passing source match the recorded proof.
    _,equivalent=sample(sys.argv[1],Path(os.environ['TMPDIR']))
    assert equivalent
