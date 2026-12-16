import csv,gzip,hashlib,json,os
from pathlib import Path
from integration import capture,counts,integrated,stage,suite

def audit(work,src,cases,run,report):
    from native import native
    from sweep import sweep
    from guard import guards
    native(work,Path(os.environ['RUST_TREE']).resolve(),run,report)
    assert report['projection_calls']==report['vectors']
    packet=work/'cases.json'
    joined=packet.read_bytes()
    try:
        packet.write_text(json.dumps(cases))
        sweep(work,src,report)
        remaining=guards(work,src,report)
    finally:
        packet.write_bytes(joined)
    files=Path('order').read_text().split()
    rows=[]
    for name in files:
        tsv=Path('oracle/mutations')/(name+'.tsv')
        data=list(csv.DictReader(tsv.open(),delimiter='\t'))
        assert data and all(r['file']==name and r['result'] in ('refused','SURVIVED') for r in data)
        rows+=data
    initial=[[r['file'],int(r['line']),r['was'],r['became']] for r in rows if r['result']=='SURVIVED']
    retests=json.loads(Path('oracle/refusals.json').read_text())['results']
    assert sorted(initial)==sorted(r[:4] for r in retests)
    ledger=list(csv.reader(Path('mutation-survivors.tsv').open(),delimiter='\t'))[1:]
    reasons=[[f,int(i),a,b] for f,i,a,b,reason in ledger if reason and f in files]
    assert sorted(reasons)==sorted(remaining)
    report['mutations']=dict(seeded=len(rows),original_six_initial_survivors=len(initial),refused=len(rows)-len(remaining),equivalent=len(remaining))

def captured(work,rust,data,meta,report):
    for name in ['capture','fields']:
        raw=(work/(name+'.jsonl')).read_bytes()
        assert gzip.decompress(Path('oracle/'+name+'.jsonl.gz').read_bytes())==raw,name
    status=counts(work,rust,'capture',meta['exit'],meta['command'].split())
    assert status['missing']==report['rungs']['3'][0]['missing']
    report['rungs']['2'].append(dict(**meta,sha256=hashlib.sha256(data).hexdigest(),log=status['log']))

def baseline(work,rust,code,report):
    stock=counts(work,rust,'stock',code,suite)
    report['rungs']['3'].append(stock)
    assert stock['dependent'] and stock['assigned']
    assert all(n.startswith('visible_fields::') for n in stock['missing'])

def suites(work,rust,report):
    baseline(work,rust,stage(work,rust),report)
    data,meta=capture(work,rust)
    captured(work,rust,data,meta,report)
    from case_index import index_cases
    index_cases(work,rust,report)
    integrated(work,rust,report)

def require_pass(report):
    stock,focused,adapter=report['rungs']['3']
    if stock['failures']!=adapter['failures'] or stock['ignored']!=adapter['ignored']:
        raise RuntimeError('stock and adapter have different test outcomes')
    # A failing stock case stays visible. Require the same named outcome in
    # both suites, including ignored tests. An incomplete suite is never parity.
    assert stock['outcomes']==adapter['outcomes']
    assert stock['exit']==adapter['exit']
    for item in (stock,focused,adapter):
        assert item['exit']==(101 if item['failed'] else 0)
        assert item['assigned'] and item['assigned']==stock['assigned']
        assert item['missing']==stock['missing']
    assert focused['failures']==stock['missing']
    report['stock_matched']=True
    report['rung_3_passed']=False
    if any(item['exit'] or item['missing'] or item['failed'] for item in (stock,focused,adapter)):
        raise RuntimeError('rung 3 blocked by Cargo failures, see oracle/*.log.gz')

def witnesses(work,run,report):
    import shutil
    from join import function
    shutil.copyfile('../shared/compile_call.lsrk',work/'compile_call.lsrk')
    shutil.copyfile('../graph/sources.lsrk',work/'sources.lsrk')
    driver=Path('../driver/compile.lsrk').read_text()
    entry='from "compile_call.lsrk" import CliCompileCall, cli_compile_begin\n'
    for name in ('cli_compile','cli_compile_path_source_all'):
        entry+=function(driver,name)
    (work/'driver_entry.lsrk').write_text(entry)
    paths=[]
    for p in sorted(Path('repro').glob('*.lsrk')):
        paths.append('need_'+p.name)
        shutil.copyfile(p,work/paths[-1])
    shutil.copyfile('../../types/shared/checked.lsrk',work/'checked.lsrk')
    raw=json.loads(run(2,[os.environ['LASER'],'test',*paths,'--json']))
    assert raw['ok'] and not raw['entry_errors']
    assert [Path(x['path']).name for x in raw['entries'] if x['status']=='complete']==paths
    report['dependency_witnesses']=raw['passed']
