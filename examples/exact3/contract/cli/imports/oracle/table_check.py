"""Build and validate the imports group's shared byte and path index."""
import json, re, shutil
from keys import stage,cases
from group_runner import evidence,run,repo,oracle,work,laser

def build():
    for f in ('name_table.lsrk','name_table_test.lsrk','oracle/keys.py','oracle/keys.rs','oracle/keys.tsv'):
        shutil.copyfile(repo/f,work/f.split('/')[-1])
    run(1,'keys_build',[laser,'build','name_table.lsrk','--release','--lean',
                         '--emit-abi','abi','--static-lib','libname_table.a'])

def check(samples):
    run(2,'keys_compare_build',['rustc','--edition=2024','-O','keys.rs','-L','native=.','-l','static=name_table','-o','keys'])
    raw=run(2,'keys_vectors',['./keys','12','--record'])
    assert raw==(work/'keys.tsv').read_text()
    evidence['rungs']['2'][-1]['vectors']=len(raw.splitlines())
    result=run(2,'keys_compare',['./keys',str(samples)])
    m=re.fullmatch(r'(\d+) tables (\d+) comparisons\s*',result)
    assert m and int(m[1])==samples and int(m[2])==2*samples
    print(result,flush=True)
    evidence['rungs']['2'][-1].update(tables=int(m[1]),comparisons=int(m[2]),seed=9357)
    names=cases(work)
    report=json.loads(run(2,'keys_replay',[laser,'test','keys_test.lsrk','--json']))
    assert report['ok'] and report['passed']==len(names) and len(report['entries'])==1
    assert report['entries'][0]['status']=='complete'
    evidence['rungs']['2'][-1]['passed']=report['passed']
    run(1,'keys_wasm_build',[laser,'build','keys_test.lsrk','--release','--lean','--target=wasm32',
                             *[x for name in names for x in ('--wasm-export','laser_'+name)],'-o','keys.wasm'])
    raw=run(2,'keys_wasm',['node',repo.parent/'shared/oracle/wasm.js','keys.wasm',*names])
    assert raw.splitlines()==names
    evidence['rungs']['2'][-1]['passed']=len(raw.splitlines())
    record=json.loads((oracle/'audits/name_table.json').read_text())
    assert record['pin']==evidence['compiler_pin'] and record['inputs']==stage(work)
    import csv
    ledger=list(csv.DictReader((repo/'mutation-survivors.tsv').open(),delimiter='\t'))
    assert len(record['mutations'])==40
    for m in record['mutations']:
        if m['result']=='refused': continue
        assert m['result']=='SURVIVED' and any(all(row[k]==m[k] for k in ['file','line','was','became'])
            and row['reason'] for row in ledger),m
    evidence['rungs']['2'].append(dict(name='audit_name_table',cwd='$WORK/keys-audit',**record))
