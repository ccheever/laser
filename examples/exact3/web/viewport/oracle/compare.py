"""Compare recorded errors without converting any failed suite into a pass."""
import hashlib,json,os,re
from pathlib import Path

def load(name):
    return json.loads(Path(name).read_text())

def panics(data):
    assert data['passed'] and data['exit']==(101 if data['failed'] else 0),data
    assert not data['errors'] and bool(data['targets_failed'])==bool(data['failed']),data
    if not data['failed']:
        assert not data['failed_tests']
        return {}
    import gzip
    log=Path(data['output'])
    text=gzip.open(log,'rt').read() if log.suffix=='.gz' else log.read_text()
    # Logs use tokens for workspaces. Normalize just the temporary root
    # before a random .tmp component. Keep the relative path and message.
    text=re.sub(r'\$(?:CARGO_TARGET_DIR|LANE_ROOT/scratch/[^"\s]+)/viewport/(?=\.tmp[a-zA-Z0-9]+/)', '$WORK/', text)
    entries=re.findall(r'(?ms)^---- (.+?) stdout ----\n(.*?)(?=^---- |^failures:|\Z)',text)
    result={}
    for name,entry in entries:
        match=re.search(r'panicked at ([^\n]+)\n([^\n]+)',entry)
        assert match and name not in result,name
        result[name]=[re.sub(r'\.tmp[a-zA-Z0-9]+/', '.tmp/', line) for line in match.groups()]
    assert len(result)==data['failed'] and sorted(result)==sorted(data['failed_tests'])
    return result

def peer_inputs():
    # The root hash alone misses implementations outside the source join.
    import tempfile
    from stage import peers
    work=Path(os.environ['TMPDIR'])
    measured={}
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        d=Path(tmp)
        (d/'text.lsrk').write_bytes(Path('vendor/base/text.lsrk').read_bytes())
        peers(d)
        for path in sorted(d.glob('*.lsrk')):
            assert (work/path.name).read_bytes()==path.read_bytes(),path
            measured[path.name]=hashlib.sha256(path.read_bytes()).hexdigest()
    for adapter in [Path('../shared/adapter/plan_view.rs'),Path('../shapes/oracle/adapter/bridge.rs'),
                    *[Path('../timers/oracle/adapter')/p for p in ('inputs.rs','common.rs','wall_time.rs')]]:
        measured[str(adapter)]=hashlib.sha256(adapter.read_bytes()).hexdigest()
    return measured

def main(evidence=None):
    if evidence is None: evidence=load('evidence.json')
    audit=load('oracle/audit.json')
    stock=load('oracle/stock-failures.json')
    body='\n'.join(Path(p).read_text() for p in Path('order').read_text().splitlines())
    sha=hashlib.sha256(body.encode()).hexdigest()
    assert sha==evidence['rung1']['sha256']==audit['sha256']==load('oracle/refusal-faults.json')['sha256']
    assert evidence['compiler_pin']==audit['compiler']==os.environ['K_PIN']
    assert evidence['rust_pin']==os.environ['EXACT3_PIN']
    release=load('oracle/release.json')
    assert release==evidence['rung2']['release'] and release['sha256']==sha
    assert release['compiler']==audit['compiler'] and release['rust']==evidence['rust_pin']
    assert release['harness']==hashlib.sha256(Path('oracle/release.rs').read_bytes()).hexdigest()
    assert stock==evidence['rung2']['stock']['web']
    assert audit==evidence['rung2']['audit']
    report=dict(sha256=sha,peers=peer_inputs(),compiler=audit['compiler'],rust=evidence['rust_pin'])
    for suite,reference in [('exact-web-routes-check',evidence['rung2']['stock']['routes']),
                            ('exact-static-web',stock),
                            ('capture',evidence['rung2']['stock']['viewport'])]:
        result=evidence['rung2']['capture'] if suite=='capture' else evidence['rung3'][suite]
        assert result['command']==reference['command']
        counts={k:[reference[k],result[k]] for k in ['passed','failed','ignored','targets_failed']
                if result[k]!=reference[k]}
        actual=panics(result)
        expected=panics(reference)
        report[suite]=dict(stock=len(expected),linked=len(actual),count_differences=counts,
            stock_only=sorted(set(expected)-set(actual)),linked_only=sorted(set(actual)-set(expected)),different=[
            k for k in sorted(set(actual)|set(expected)) if actual.get(k)!=expected.get(k)])
    from recheck import tests
    from fingerprint import digest,verified
    from pressure import limited
    work=Path(os.environ['TMPDIR'])
    previous=verified(work)
    assert evidence['cached_faults']['record']==hashlib.sha256(Path('oracle/audit/round2/record.json').read_bytes()).hexdigest()
    assert evidence['rung2']['mutations']==previous['mutations']
    assert evidence['rung2']['pointer_guards']==previous['pointer_guards']
    assert audit['retested']==previous['retested']
    current=tests()+'\n'+limited(Path('pointer.lsrk').read_text())
    assert hashlib.sha256(current.encode()).hexdigest()==audit['tests_sha256']
    assert digest(work,tests())==audit['inputs']
    report['mutation_inputs']=digest(work,current)
    from samples import samples
    report['default']=samples(audit)
    sample=evidence['rung2']['mutations']
    report['sample']=dict(seed=1879,total=len(sample),refused=sum(r['result']=='refused' for r in sample))
    from recheck import table,key
    equivalent={key(r) for r in table(Path('mutation-survivors.tsv')) if r['reason'].strip()}
    report['sample']['survived']=[key(r) for r in sample if r['result']=='SURVIVED']
    assert len(sample)==3*len(Path('round2.order').read_text().splitlines()) and all(r['result']=='refused' or
        (r['result']=='SURVIVED' and key(r) in equivalent) for r in sample)
    assert all(t[-1] in ('refused','equivalent') for t in audit['retested'])
    assert len(audit['historical_review']['review'])==10 and all(r[-1]=='refused' for r in audit['historical_review']['review'])
    Path('oracle/comparison.json').write_text(json.dumps(report,indent=2)+'\n')
    for suite in ('exact-web-routes-check','exact-static-web','capture'):
        assert not report[suite]['different'] and not report[suite]['count_differences'],(suite,report[suite])

if __name__=='__main__': main()
