"""Carry measurements forward only for unchanged files and their own cases."""
from pathlib import Path
import csv,hashlib,json,os,re,sys
import replay

def signature(file):
    kind=file.stem
    h=hashlib.sha256(file.read_bytes())
    if kind in ('arms','census','documents','publication'):
        # These four samples postdate the policy vectors and all guard
        # fixes. Exclude independent selector and file-map cases.
        for p in sorted(Path('oracle').glob('*.lsrk')):
            if p.name not in ('files.lsrk','selector.lsrk'): h.update(p.read_bytes())
        for test in replay.cases():
            if not re.search(r'fn test_web_split_(files|selector)_|const WEB_SPLIT_FIXTURE_',test): h.update(test.encode())
        h.update(Path('oracle/runtime.tsv').read_bytes())
        return h.hexdigest()
    if kind=='files':
        h.update(Path('oracle/files.lsrk').read_bytes())
        h.update(Path('oracle/files.tsv').read_bytes())
    if kind=='runtime':
        h.update(Path('oracle/runtime.tsv').read_bytes())
        h.update(Path('oracle/runtime_tests.lsrk').read_bytes())
    elif kind=='selector':
        h.update(Path('oracle/selector.lsrk').read_bytes())
    elif kind in ('initializer','library'):
        case=re.search(r'(?ms)^pub fn test_web_split_invalid_initializer.*?(?=^pub fn)',Path('oracle/boundaries.lsrk').read_text())
        if kind=='initializer': h.update(case[0].encode())
        else: h.update(Path('oracle/examples.rs').read_bytes())
    for test in replay.cases():
        if 'fn web_split_words(' in test or f'fn test_web_split_{kind}_' in test:
            h.update(test.encode())
    return h.hexdigest()

def plan():
    saved=json.loads(Path('oracle/retained.json').read_text())
    keep={k:v for k,v in saved.items() if Path(k).is_file() and v['signature']==signature(Path(k))}
    fresh=[p.stem for p in sorted(Path('.').glob('*.lsrk')) if p.name not in keep]
    return keep,fresh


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
    assert len(rows)==int(os.environ.get("MUTATIONS","8"))>0, (p,len(rows))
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
