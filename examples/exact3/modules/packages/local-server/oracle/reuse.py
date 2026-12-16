"""Verify the current reachable tests and preserve the pin for each sample."""
import csv

def scan_inputs(files):
    inputs=files+['oracle/'+f for f in ('compare.lsrk','private.lsrk','projection.lsrk','vectors.txt',
            'mutations.py','wasm.cjs','mutations.tsv','run.py')]+['check.sh','mutation-survivors.tsv']
    inputs+=sorted(str(p.relative_to(root)) for p in root.glob('vendor/*/*.lsrk'))
    return {f:hashlib.sha256((root/f).read_bytes()).hexdigest() for f in inputs}

def reuse(files,joined):
    record=json.loads((root/'oracle/scan.json').read_text())
    assert record['joined_sha256']==joined, 'changed K program'
    assert scan_inputs(files)==record['sha256'], 'scan inputs or results changed'
    with (root/'oracle/mutations.tsv').open() as report:
        rows=list(csv.DictReader(report,delimiter='\t'))
    assert {r['file'] for r in rows}==set(files)
    assert all(r['result']=='refused' for r in rows)
    reports={}
    src=program((root/'oracle/vectors.txt').read_text())
    for name in files:
        selected=slice_program(src,name)
        digest=hashlib.sha256(selected.encode()).hexdigest()
        lines=(root/name).read_text().splitlines()
        samples=[r for r in rows if r['file']==name]
        assert all(r['source']==lines[int(r['line'])-1].strip() for r in samples)
        n=len(samples)
        reports[name]=dict(program_sha256=digest,seeded=n,refused=n,equivalent=0)
    assert reports==record['mutations']
    pins=record['scan_compilers']
    assert set(pins)==set(files)
    for name in files:
        pin=pins[name]
        assert re.fullmatch('[0-9a-f]{40}',pin['laser'])
        assert re.fullmatch('[0-9a-f]{64}',pin['binary_sha256'])
    assert hashlib.sha256(json.dumps([reports,pins],sort_keys=True).encode()).hexdigest()==record['campaign_sha256']
    shutil.copyfile(root/'oracle/mutations.tsv',work/'mutations.tsv')
    print('Verified',len(rows),'recorded mutations from',sorted({p['laser'] for p in pins.values()}),flush=True)
    return dict(mutations=reports,scan_mode='verified archive',scan_compilers=pins)
