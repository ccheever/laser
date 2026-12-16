"""Retain unchanged per-source results with the inputs and pin that produced them."""
import hashlib,json,os,shutil,subprocess
from pathlib import Path
import selected,piece,boundaries,logprobe,log_retry

def fingerprint():
    sources=[Path(p) for p in Path('order').read_text().split()]
    sources+=list(sorted(Path('vendor/base').glob('*.lsrk')))
    sources+=[Path(p) for p in ['order','../process/policy.lsrk','../types.lsrk','check.sh']]
    sources+=[p for p in sorted(Path('oracle').rglob('*')) if p.is_file()
              and p.suffix in ('.py','.lsrk','.cjs','.rs','.json') and not p.name.endswith('-faults.json')
              and p.name!='retries.json']
    return {str(p):selected.digest(p) for p in sources} | {
        'compiler':subprocess.check_output([os.environ['LASER'],'--version'],text=True).strip()}

def source(folder):
    from vectors import stage
    stage(folder)
    shutil.copyfile(os.environ.get('LO_STORAGE_TYPES','../types.lsrk'),folder/'types.lsrk')
    lines='\n'.join(Path(p).read_text() for p in Path('order').read_text().split()).splitlines()
    return '\n'.join(sorted(lines,key=lambda line:not line.startswith('from "')))

def extra_tests():
    return '\n'.join(p.read_text() for p in sorted(Path('oracle').glob('*_test.lsrk')))

def prior():
    report=Path('oracle/mutations.json')
    data=json.loads(report.read_text())
    # The original order and fast command remain reproducible in isolation.
    frozen=Path('oracle/history')
    names=(frozen/'order').read_text().split()
    assert list(Path('order').read_text().split()[:len(names)])==names
    assert set(data['results'])==set(names)
    names.remove('retention.lsrk')
    before=fingerprint()
    for file,sha in data['inputs'].items():
        if file in ('order','oracle/fault.py','retention.lsrk'):
            assert selected.digest(frozen/Path(file).name)==sha
        else:
            assert before[file]==sha,file
    faults=[r for file in names for r in data['results'][file]]
    survivors=[f for f in faults if f['result']!='refused']
    checks=boundaries.verify(survivors,report)
    return dict(files=names,compiler=data['inputs']['compiler'],refused=len(faults),
                boundary_tests=checks,command=' '.join(data['command']))

def verify():
    original=prior()
    results={}
    for key in [*piece.parts,*logprobe.parts]:
        data=selected.audit(key)
        rows=data['rows']
        survivors=[r for r in rows if r['result']=='SURVIVED']
        import retry
        checks=(log_retry if key in logprobe.parts else retry).verify(key,survivors)
        results[key]=dict(refused=len(rows),additional_checks=checks,command=' '.join(data['command']),
                          record=selected.digest(Path('oracle',key+'-faults.json')))
    return dict(prior=original,changed=results)
