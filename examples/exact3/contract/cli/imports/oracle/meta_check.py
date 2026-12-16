"""Verify the base snapshot and exercise the package manifest projection."""
import csv,json,re,shutil
from group_runner import evidence,run,repo,oracle,work,laser
from meta import stage,rust_args

def check(samples):
    base=repo/'vendor/base'
    latest=sorted((repo/'../../../base/snapshot').glob('[0-9]*'))[-1]
    print('JSON dependencies compared by content against',latest.name)
    for name in ('fields','text','number','json','pull','radix'):
        src=base/(name+'.lsrk')
        assert src.read_bytes()==(latest/src.name).read_bytes(),src.name
        shutil.copyfile(src,work/src.name)
    for f in ('metadata.lsrk','metadata_test.lsrk','oracle/meta.py','oracle/meta_test.rs','oracle/adapter/metadata.rs'):
        shutil.copyfile(repo/f,work/f.split('/')[-1])
    run(1,'metadata_build',[laser,'build','metadata.lsrk','--release','--lean',
                              '--emit-abi','abi','--static-lib','libmetadata.a'])
    # The host build graph can include another serde_json for build scripts.
    # Use the dependency with the same raw_value feature as contract.
    messages=[json.loads(line) for line in (work/'cargo.log').read_text().splitlines()
              if line.startswith('{')]
    selected=[m for m in messages if m.get('target',{}).get('name')=='serde_json'
              and 'raw_value' in m.get('features',[]) and m.get('reason')=='compiler-artifact']
    assert selected
    (work/'metadata_cargo.log').write_text('\n'.join(map(json.dumps,selected+messages)))
    rust_args(work,work/'metadata_cargo.log')
    run(2,'metadata_driver',['rustc','@meta.args'])
    result=run(2,'metadata_compare',['./meta_test',str(samples)])
    assert result.strip()==f'{samples} manifests'
    print(result,flush=True)
    evidence['rungs']['2'][-1].update(comparisons=samples,seed=137,features=selected[0]["features"])
    cases=(work/'metadata_test.lsrk').read_text()
    names=re.findall(r'^pub fn (test_cli_\w+)\(',cases,re.M)
    (work/'meta_cases.lsrk').write_text((work/'metadata.lsrk').read_text()+'\n'+cases)
    report=json.loads(run(2,'metadata_replay',[laser,'test','meta_cases.lsrk','--json']))
    assert report['ok'] and report['passed']==len(names) and len(report['entries'])==1
    assert report['entries'][0]['status']=='complete'
    evidence['rungs']['2'][-1]['passed']=report['passed']
    run(1,'metadata_wasm_build',[laser,'build','meta_cases.lsrk','--release','--lean','--target=wasm32',
                                 *[x for name in names for x in ('--wasm-export','laser_'+name)],'-o','metadata.wasm'])
    raw=run(2,'metadata_wasm',['node',repo.parent/'shared/oracle/wasm.js','metadata.wasm',*names])
    assert raw.splitlines()==names
    evidence['rungs']['2'][-1]['passed']=len(names)
    record=json.loads((oracle/'audits/metadata.json').read_text())
    assert record['pin']==evidence['compiler_pin'] and record['inputs']==stage(work)
    ledger=list(csv.DictReader((repo/'mutation-survivors.tsv').open(),delimiter='\t'))
    assert len(record['mutations'])==40
    for m in record['mutations']:
        if m['result']=='refused': continue
        assert m['result']=='SURVIVED' and any(all(row[k]==m[k] for k in ['file','line','was','became'])
            and row['reason'] for row in ledger),m
    evidence['rungs']['2'].append(dict(name='audit_metadata',cwd='$WORK/meta-audit',**record))
    for name in ['root','glob','exports','manifest']:
        shutil.copyfile(repo.parent/'paths'/(name+'.lsrk'),work/(name+'.lsrk'))
    for name in ['manifest','exports']:
        run(1,'paths_'+name,[laser,'build',name+'.lsrk','--release','--lean',
             '--emit-abi','abi','--static-lib','lib'+name+'.a'])
