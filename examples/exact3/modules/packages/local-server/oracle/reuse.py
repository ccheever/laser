"""Verify a recorded sweep without attributing it to the current compiler."""
import csv

def reuse(files,joined):
    record=json.loads((root/'oracle/scan.json').read_text())
    assert record['joined_sha256']==joined, 'changed K program'
    inputs=files+['oracle/'+f for f in ('compare.lsrk','private.lsrk','projection.lsrk','vectors.txt',
            'mutations.py','wasm.cjs','mutations.tsv')]+['mutation-survivors.tsv']
    hashes={f:hashlib.sha256((root/f).read_bytes()).hexdigest() for f in inputs}
    assert hashes==record['sha256'], 'scan inputs or results changed'
    with (root/'oracle/mutations.tsv').open() as report:
        rows=list(csv.DictReader(report,delimiter='\t'))
    assert {r['file'] for r in rows}==set(files)
    # This archived campaign had no exceptions. Never infer equivalence.
    assert all(r['result']=='refused' for r in rows)
    reports={}
    src=program((root/'oracle/vectors.txt').read_text())
    original=program((root/'oracle/vectors.txt').read_text(),archive=True)
    assert hashlib.sha256(source(archive=True).encode()).hexdigest()==record['original_joined_sha256']
    for name in files:
        selected=slice_program(src if name in record['additional'] else original,name)
        digest=hashlib.sha256(selected.encode()).hexdigest()
        n=sum(r['file']==name for r in rows)
        reports[name]=dict(program_sha256=digest,seeded=n,refused=n,equivalent=0)
    assert reports==record['mutations']
    shutil.copyfile(root/'oracle/mutations.tsv',work/'mutations.tsv')
    pins={name:record['additional'].get(name,dict(laser=record['laser'],
          binary_sha256=record['binary_sha256'])) for name in files}
    print('Verified',len(rows),'recorded mutations from',sorted({p['laser'] for p in pins.values()}),flush=True)
    return dict(mutations=reports,scan_mode='verified archive',scan_compilers=pins)
