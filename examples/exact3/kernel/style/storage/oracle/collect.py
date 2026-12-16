"""Combine results only after every phase completes on the same tools."""
import csv
import json
import hashlib
import shutil
import re
from run import tests
from driver import c,here,cargo_bindings


def joined_fixture():
    # The group name doubles as a root generator fixture key. Check that
    # merging the two suites really selects every test in the flat join.
    entry=c.work/'joined_storage_probe.lsrk'
    body=(c.work/'style.lsrk').read_text()+'\n'+tests()
    c.declared(body)
    entry.write_text(body)
    expected=set(re.findall(r'(?m)^(?:pub )?fn (test_\w+)\(',body))
    result=json.loads(c.run(c.laser,'test',entry,'--json'))
    assert result['ok'] and result['arms']==c.arms
    assert {t['name'] for t in result['entries'][0]['tests']}==expected
    assert 'test_ks_storage_0' in expected and 'test_ks_storage_fields' in expected
    return dict(passed=result['passed'],arms=result['arms'],names=sorted(expected))



def resolve_rows():
    logs=[]
    for folder,env in [('stock',None),('integrated',cargo_bindings())]:
        path=c.work/folder/'kernel/style/examples/resolve_rows.rs'
        shutil.copy(here/'oracle/resolve_rows.rs',path)
        try:
            logs.append(c.cargo(folder,'run','-p','exact-kernel-style','--example',path.stem,env=env))
        finally:
            path.unlink()
    stock,integrated=logs
    rows=stock.splitlines()
    assert len(rows)==7*256 and len(integrated.splitlines())==len(rows)
    for expected,actual in zip(rows,integrated.splitlines()):
        assert expected==actual,(expected,actual)
    assert stock==integrated
    return dict(calls=len(rows),changed=sum(line.split()[2]=='true' for line in rows),
                sha256=hashlib.sha256(stock.encode()).hexdigest())


def collect():
    pieces={name:json.loads((c.work/(name+'.json')).read_text())
            for name in ('foundations','combined','focused')}
    report=pieces.pop('combined')
    for item in [report,*pieces.values()]:
        assert not item['failures'] and item['rung1']['native64']['approved']
        for field in ('host','compiler_pin','compiler_version','rust_pin','rustc','compiler_sha256'):
            assert report[field]==item[field],field
    for name,item in pieces.items():
        assert item['rung2']['refused'] and item['rung2']['arms']==c.arms
        assert item['wasm32']['tests']
        for key in ('setup','rung1','rung2','wasm32'):
            report[key][name]=item[key]
    from footprint import verify
    report['setup']['foundations']['sweep_inputs_sha256']=verify()
    r3=report['rung3']
    assert r3['stock']==r3['overlay'] and r3['skipped_calls'] and r3['regressions']
    assert r3['stock_storage']==r3['integrated_storage']
    vectors=(here/'oracle/vectors.txt').read_bytes()
    assert r3['stock_storage']['sha256']==hashlib.sha256(vectors).hexdigest()
    assert len(r3['regressions'])==6 and len(r3['dependent']['failed_without'])==5
    assert report['rung2']['generated_inputs']['per_entry']>=1_000_000
    assert sum(report['rung2']['generated_schemas'].values())>=1_000_000
    c.stage=r3
    r3['resolve_rows']=resolve_rows()
    c.stage=report['wasm32']
    wasm=c.work/'style.wasm'
    assert c.stage['bytes']==wasm.stat().st_size>0
    c.stage['sha256']=hashlib.sha256(wasm.read_bytes()).hexdigest()
    c.stage['storage_calls']=json.loads(c.run('node',here/'oracle/wasm.mjs',wasm))
    exports=set()
    for module in (here/'SOURCES.txt').read_text().splitlines():
        exports.update(re.findall(r'@export_abi\npub fn (ks_\w+)\(', (here/module).read_text()))
    assert exports=={'ks_'+name for name in c.stage['storage_calls']}
    assert exports<=r3['skipped_calls'].keys()
    r3['storage_exports']=sorted(exports)
    from answers import changes
    assert set(r3['changed_answers'])==set(changes)
    assert r3['adapter_replay']['relative_cases']==report['rung2']['foundations']['vectors']['relative']
    assert report['rung2']['resolved_rounds']['rounds']>=1_000_000
    assert set(r3['changed_answers'])<=set(r3['skipped_calls'])
    assert report['rung2']['storage_rounds']['rounds']>=1_000_000
    assert report['setup']['focused']['facade']['predicates']==768
    for name,key in [('foundations','foundations'),('combined','style'),('focused','storage')]:
        source=c.work/(key+'.lsrk')
        info=report['rung1'] if name=='combined' else report['rung1'][name]
        assert info['sha256']==hashlib.sha256(source.read_bytes()).hexdigest()
    c.stage=report['rung2']
    c.stage['joined_fixture']=joined_fixture()
    report['profile']=dict(cargo='release',lto=False,offline=True,locked=True)
    rows=list(csv.DictReader((here/'coverage.csv').open()))
    assert len(rows)==len(set(r['rust_path'] for r in rows))==12
    with open('GROUPS.tsv') as groups:
        group,=[r for r in csv.DictReader(groups,delimiter='\t') if r['group']=='storage']
        assert sorted(r['rust_path'] for r in rows)==sorted(group['paths'].split(','))
    for row in rows:
        assert row['rung']=='3'
        assert all((here/k).exists() for k in row['k_paths'].split())
        bucket=report.setdefault('coverage',{}).setdefault(row['status'],dict(files=0,lines=0))
        bucket['files']+=1
        bucket['lines']+=int(row['rust_lines'])
        path=c.rust/row['rust_path']
        assert path.read_bytes().count(b'\n')==int(row['rust_lines']),path
        if row['kind']=='test': assert row['status']=='replayed'
    report['group']='storage'
    report['coverage_sha256']=hashlib.sha256((here/'coverage.csv').read_bytes()).hexdigest()
    report['scope']='Storage rows only. Other groups participate through the combined overlay.'
    (c.work/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
    print('passed',r3['overlay'],'bindings',len(r3['skipped_calls']))


if __name__=='__main__':
    collect()
