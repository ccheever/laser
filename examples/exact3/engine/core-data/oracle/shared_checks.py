"""Keep the import, the real image reader and the small consumer benchmark separate."""
import csv, hashlib, io, json, os, re, shutil
from pathlib import Path
from focus import focused
from native import complete
from seeded import reject_faults

module=Path('shared/core_data.lsrk')
client=Path('shared/core_data_test.lsrk')

def digest(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()

def build_shared(run,laser,scratch):
    proof=json.loads(run(laser,'verify',module,'--lean','--json'))
    assert proof['ok'] and proof['lean_certify_ok']
    for p in (module,Path('oracle/shared_bench.lsrk')):
        shutil.copyfile(p,scratch/p.name)
    run(laser,'build',scratch/'shared_bench.lsrk','--release','--lean','--emit-abi',
        scratch/'sharedabi','--static-lib',scratch/'libshared.a')
    os.environ['CD_SHARED']=str(scratch/'sharedabi/shared_bench.rs')
    run(laser,'build',client,'--target=wasm32','--release','--lean','-o',scratch/'shared.wasm')
    return dict(source_sha256=digest(module),client_sha256=digest(client),
                approved=proof['lean_approved_sites'],residual=proof['lean_total_sites']-proof['lean_approved_sites'])

def replay_shared(run,laser,scratch,work,cargo,example,raw):
    example('shared_data','core_shared')
    try:
        vector=run('cargo','run','--quiet','--release',*cargo,'--example','core_shared',cwd=work)
    finally:
        (work/'engine/core-data/examples/core_shared.rs').unlink()
    tests=client.read_text()
    assert vector.startswith('pub fn test_cd_shared_rust()') and tests.count(vector)==1,vector
    source=module.read_text()
    linked=scratch/'shared_link.lsrk'
    link=Path('oracle/shared_link.lsrk').read_text()
    linked.write_text(focused(raw+source+'\n'+link+'\n'+vector.replace('shared_boot','shared_link'),{'shared_link'}))
    results={}
    for path in (client,linked):
        verdict=json.loads(run(laser,'test',path,'--json','--native-timeout-ms','3600000'))
        complete(verdict,path)
        assert verdict['ok'] and verdict['passed']==path.read_text().count('pub fn test_')>0
        results[path.stem]=dict(passed=verdict['passed'],arms=verdict['arms'],sha256=digest(path))
    count=int(run('node','oracle/wasm.js',scratch/'shared.wasm','all'))
    assert count==results[client.stem]['passed']
    # Wasm cannot expose public arena parameters at the ABI. Only for the
    # single-module mutation runner, keep the helpers local to this file.
    controls=scratch/'shared_controls'
    controls.mkdir(exist_ok=True)
    refused=reject_faults(run,laser,controls,source.replace('pub fn ','fn '),
                          re.sub(r'(?m)^from .*\n','',tests),'oracle/shared_edits.tsv')
    return dict(tests=results,wasm32=count,mutations=refused,
                vector_sha256=hashlib.sha256(vector.encode()).hexdigest())

def time_shared(run,scratch,work,cargo,example):
    example('shared_bench','core_shared_bench')
    binary=scratch.parent/'release/examples/core_shared_bench'
    try:
        run('cargo','rustc','--release',*cargo,'--example','core_shared_bench','--',
            '-L',scratch,'-l','static=shared',cwd=work)
        samples=run(binary)
        rows=list(csv.DictReader(io.StringIO(samples)))
        assert len(rows)==30
        peaks={}
        for n in ('1','256'):
            group=[r for r in rows if r['turns']==n]
            assert len(group)==15
            peaks[n]={}
            for i,kind in enumerate(('paired','k','shipping')):
                answer,peak=run('python3','-B','oracle/shared_peak.py',binary,str(i),n).split()
                assert {r['checksum'] for r in group}=={answer}
                peaks[n][kind]=int(peak)
        (scratch/'shared.csv').write_text(samples)
        return dict(rounds=15,peak_process_bytes=peaks,sha256=digest(scratch/'shared.csv'))
    finally:
        (work/'engine/core-data/examples/core_shared_bench.rs').unlink()
