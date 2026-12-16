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
        # harvest() restored the exact source tree before the stock build.
        assert (i.build/"swift_hooks.rs").read_bytes()==(i.reference/"build/swift_hooks.rs").read_bytes()
        from hostcheck import products
        i.tests('stock')
        if platform.system()=='Darwin': report['stock_products']=products(i.tree)
        probes=i.probes()
        (work/'probes.json').write_text(json.dumps(probes,indent=2))
        i.tests('linked')
        if platform.system()=='Darwin':
            report['linked_products']=products(i.tree)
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
    stock,linked=result['stock'],result['linked']
    expected={'library','dependent'}
    if platform.system()=='Darwin': expected.update(['motion_ios','scroll_edge','scroll_p9'])
    assert set(stock)==set(linked)==expected
    result['failures_match']=all(sorted(stock[k]['failures'])==sorted(linked[k]['failures']) for k in expected)
    def ran(item):
        return (item['suites']>0 and item['passed']>0 and item['failed']==len(item['failures'])
                and item['exit']==(101 if item['failed'] else 0))
    result['parity']=result['failures_match'] and all(
        ran(stock[k]) and ran(linked[k]) and
        all(stock[k][f]==linked[k][f] for f in ('cmd','suites','passed','failed','ignored','filtered'))
        for k in expected)
    if platform.system()=='Darwin':
        result['host_compile_only']=json.loads((work/'compile.json').read_text())
        host=result['host_compile_only']
        result['parity'] &= ran(host) and host['passed']==2 and not host['exit']
    result['passed']=result['parity'] and all(not d['exit'] for d in linked.values())
    report['integration']=result
    assert len(group['stock'])==8 and group['stock']==group['linked']
    probes=result['probes']
    assert probes['refused']==len(probes['calls'])==16
    assert set(probes['calls'])==set(probes['sensitive'])==set(probes['discard_refused'])
    return result['passed']
