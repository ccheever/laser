"""Report all failures even when the stock package fails its own checks."""
import json, hashlib, platform
from pathlib import Path
from fixtures import cases

def fingerprint(k):
    h=hashlib.sha256(k.encode())
    for p in sorted(Path('oracle/adapter').glob('*.rs'))+[
        Path('../selection/oracle/adapter/views.rs'),Path('oracle/harvest.rs'),
        Path('oracle/fixtures.py'),Path('oracle/vectors.json'),Path('oracle/providers.json')]:
        h.update(p.read_bytes())
    return h.hexdigest()

def integration(report,k,read_only=False):
    import integration as i
    work=i.work
    if not read_only:
        i.prepare()
        i.tests('stock')
        probes=i.probes()
        (work/'probes.json').write_text(json.dumps(probes,indent=2))
        i.tests('linked')
        if platform.system()=='Darwin':
            from compile_probes import run
            (work/'compile.json').write_text(json.dumps(run(),indent=2))
    result={name:json.loads((work/(name+'.json')).read_text()) for name in ('probes','stock','linked')}
    result['sha256']=fingerprint(k)
    result['fixture_count']=cases(i.reference.parent).count('r####"')
    result['provider_completions']=len(json.loads(Path('oracle/providers.json').read_text()))
    group={}
    for variant in ['stock','linked']:
        log=(work/(variant+'-library.log')).read_text()
        group[variant]=[line.split()[1] for line in log.splitlines() if line.startswith(('test build::swift_hooks::window_hooks::tests::','test build::swift_hooks::tests::scroll::')) and line.endswith(' ... ok')]
    result['group_passes']=group
    result['failures_match']=all(result['stock'][kind]['failures']==details['failures'] for kind,details in result['linked'].items())
    result['passed']=all(not details['exit'] and details['suites'] and details['passed'] for run in ['stock','linked'] for details in result[run].values())
    if platform.system()=='Darwin':
        result['host_compile_only']=json.loads((work/'compile.json').read_text())
        result['passed'] &= result['host_compile_only']['passed']==2 and not result['host_compile_only']['exit']
    report['integration']=result
    assert len(group['stock'])==8 and group['stock']==group['linked']
    assert result['probes']['refused']==16
    return result['passed']
