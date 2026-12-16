"""Keep historical compiler identities separate from the current replay."""
import hashlib
import json
from pathlib import Path


def implementations():
    return sorted([*Path('.').glob('*.lsrk'),*Path('shared').glob('*.lsrk')])


def fingerprint(name, pin):
    h=hashlib.sha256()
    def add(label, data):
        h.update(label.encode()+b'\0'+len(data).to_bytes(8,'big')+data)
    add('compiler',pin.encode())
    source,=[p for p in implementations() if p.stem==name]
    for path in [source,Path('oracle',name+'-mutations.tsv')]:
        add(str(path),path.read_bytes())
    if name=='release':
        for path in [Path('oracle',f) for f in ['release_client.lsrk','shared_check.py','test_report.py','portable.cjs']]:
            add(str(path),path.read_bytes())
        return h.hexdigest()
    for p in sorted(Path('vendor').rglob('*')):
        # Contract and JS are linked only in repro/check.py, never in a sweep.
        if p.is_file() and p.parts[1] not in ('contract','js'):
            add(str(p),p.read_bytes())
    for p in sorted(Path('oracle').glob('*')):
        if p.name in ('cases.tsv','mutation-runs.json') or p.name.endswith('-mutations.tsv'):continue
        if p.suffix in ('.tsv','.gz') or p.name in ('replay.py','node_cases.py','more.py','link_check.rs'):
            add(str(p),p.read_bytes())
    for file in ('protocol','sweep_vectors'):
        tests=Path('oracle',file+'.lsrk').read_text().split('pub fn ')[1:]
        for test in tests:
            if test.startswith('test_mac_'+name+'_'):
                add(file,test.rstrip().encode())
    return h.hexdigest()


def check_samples():
    records=json.loads(Path('oracle/mutation-runs.json').read_text())
    assert set(records)=={p.stem for p in implementations()}
    for name,row in records.items():
        assert row['checkout_context']==sweep_context(name),f'changed sweep context for {name}'
        assert row['sha256']==fingerprint(name,row['compiler']),f'stale mutation evidence for {name}'
    return {k:v['compiler'] for k,v in records.items()}


def sweep_context(name, read=Path.read_bytes):
    """Hash the actual runner and local compilation dependencies, apart from the target."""
    path=Path('oracle')
    if name=='release':
        runner='shared_check.py'
        inputs=[path/'release_client.lsrk',path/'test_report.py',path/'portable.cjs',Path('check.sh')]
    elif name=='artifact':
        runner='focused.py'
        inputs=[Path('bytes.lsrk'),Path('shared/release.lsrk')]
    elif name in ('links','links_optional','links_desktop','captured','weights'):
        runner='link_sweep.py'
        order=read(Path('order')).decode().split()
        inputs=[Path(p) for p in order[:order.index('links.lsrk')+1] if not p.startswith('vendor/')]
        inputs.extend([Path('order'),path/'vendor.py'])
    elif name in ('config','bytes','calls','launch','native_views','reader','updates'):
        runner='sweep.py'
        inputs=[Path('bytes.lsrk'),path/'vendor.py']
        if name=='bytes':
            inputs.extend(Path(n+'.lsrk') for n in ('calls','updates','native_views','reader','launch'))
    else:
        runner='focused.py'
        inputs=[Path(n+'.lsrk') for n in ('bytes','config','validate')]
        extra={
            'features':'build plist prebuilt manifest node_features',
            'node_features':'build plist prebuilt manifest features',
            'providers':'plist manifest', 'options':'manifest',
            'validate':'plist','build':'plist prebuilt manifest',
            'prebuilt':'plist manifest', 'documents':'resources',
        }
        inputs.extend(Path(n+'.lsrk') for n in extra.get(name,'').split())
        if name=='prebuilt':inputs.append(path/'pack_guards.py')
    inputs.extend([path/runner,path/'sdk.sh',path/'all_sweeps.sh'])
    h=hashlib.sha256()
    for p in sorted(set(inputs)-{Path(name+'.lsrk')}):
        h.update(str(p).encode()+b'\0'+hashlib.sha256(read(p)).digest())
    return h.hexdigest()
