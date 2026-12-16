"""Join the standalone key table with the existing edit module."""
from stage import *
import hashlib,json,csv,sys

def source():
    header,body=Path('lookup.lsrk').read_text().split('\n',1)
    core='\n'.join(Path(x).read_text() for x in Path('sources.txt').read_text().splitlines())
    return header+'\n'+core+'\n'+body

def differential(run):
    shutil.copy(here/'key_sweep.rs',work)
    run(2,['rustc','--edition=2024','-Awarnings','-O','key_sweep.rs','-L','native=.','-l','static=forma_edit'])
    n,raw,paths=map(int,run(2,['./key_sweep','2000000']).split())
    assert n==2000000 and 0<raw<paths
    return dict(iterations=n,per_mode=n//2,seed='8157f3da',raw_hits=raw,path_hits=paths)

def audit_keys():
    # This owner imports only base/table. Unchanged core mutation trials
    # continue to use their original, byte-identical join and fixtures.
    import audit,verify
    directory=work/'audit-lookup'
    directory.mkdir(exist_ok=True,parents=True)
    tests=(here/'lookup_tests.lsrk').read_text()
    cases=tests+verify.wasm_driver(tests)[1]
    files=[Path('lookup.lsrk'),Path('../vendor/base/table.lsrk'),
           *[Path('oracle')/s for s in ['lookup_tests.lsrk','lookup.py','verify.py','wasm.js']]]
    fast=('cat lookup.lsrk cases.k > trial.lsrk && "$LASER" build trial.lsrk --target=wasm32 '
          '--lean --wasm-export laser_cli_fe_wasm -o tests.wasm && node wasm.js')
    full='cat lookup.lsrk lookup_tests.lsrk > native.lsrk && "$LASER" test native.lsrk'
    params=['--jobs','2','--max','40','--seed','6','--timeout','180','--fast',fast,'--run',full]
    inputs=dict(pin=os.environ['K_PIN'],sha256=audit.digests(files),rendered=audit.sha(cases.encode()),args=params)
    cache=here/'lookup-mutations.json'
    ledger=here/'lookup-mutations.tsv'
    saved=json.loads(cache.read_text()) if cache.exists() else {}
    if saved.get('inputs')!=inputs or not ledger.exists() or saved.get('ledger')!=audit.sha(ledger.read_bytes()):
        for p in files:shutil.copy(p,directory)
        (directory/'cases.k').write_text(cases)
        dest=work/'lookup-results.tsv'
        dest.unlink(missing_ok=True)
        env=dict(os.environ,TMPDIR=str(work))
        if compatible_sdks():env.setdefault('SDKROOT',str(compatible_sdks()[0]))
        r=subprocess.run(['kmutate','lookup.lsrk','--root','.',*params,'--out',dest],cwd=directory,env=env)
        assert r.returncode in (0,1) and dest.exists()
        with dest.open() as f:rows=list(csv.DictReader(f,delimiter='\t'))
        assert len(rows)==40
        for row in rows:row.pop('seconds',None)
        with ledger.open('w') as f:
            writer=csv.DictWriter(f,fieldnames=rows[0],delimiter='\t',lineterminator='\n')
            writer.writeheader()
            writer.writerows(rows)
        cache.write_text(json.dumps(dict(inputs=inputs,ledger=audit.sha(ledger.read_bytes())),indent=2)+'\n')
    with ledger.open() as f:rows=list(csv.DictReader(f,delimiter='\t'))
    source=files[0].read_text().splitlines()
    assert len(rows)==40 and all(r['file']=='lookup.lsrk' and source[int(r['line'])-1].strip()==r['source'] for r in rows)
    bad=audit.unexpected(rows)
    assert not bad,bad
    return dict(command='python3 -B oracle/lookup.py',mutations=len(rows),refused=sum(r['result']=='refused' for r in rows),
                equivalent=sum(r['result']=='SURVIVED' for r in rows),unexplained=bad)

if __name__=='__main__':print(audit_keys())
