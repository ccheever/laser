"""Replay unchanged controls. Only the explicit sweep command builds mutants."""
import csv,json,tempfile
from pathlib import Path
import edges,late

def verify(folder,work,e,change):
    new=Path('oracle/changed')
    names=[k for k in Path('order').read_text().splitlines() if k not in (folder/'order').read_text().splitlines()]
    assert names[0]=='products.lsrk'
    e['new_sweeps']={}
    for name in names:
        key=Path(name).stem
        inputs=json.loads((new/(key+'.json')).read_text())
        current=change.pins(key)
        if key in ('products','verdict','paths'):
            # The historical stages never imported this later sibling.
            current['hashes'].pop('vendor/shared/unit_catalog.lsrk',None)
            assert all('unit_catalog.lsrk' not in Path(p).read_text() for p in current['hashes']
                       if p.endswith('.lsrk') and not p.startswith('vendor/'))
        assert inputs['inputs']==current,name
        with open(new/(key+'.tsv')) as stream:
            rows=list(csv.DictReader(stream,delimiter='\t'))
        assert len(rows)==40 and all(r['file']==name and r['result'] in ('SURVIVED','refused') for r in rows)
        survivors={(int(r['line']),r['was'],r['became']) for r in rows if r['result']=='SURVIVED'}
        with open('mutation-survivors.tsv') as stream:
            equivalent={(int(r['line']),r['was'],r['became']) for r in csv.DictReader(stream,delimiter='\t') if r['file']==name}
        change.run(key,work/'art.wasm')
        if key=='products':
            with tempfile.TemporaryDirectory(dir=work) as temp:
                edges.replay(Path(temp),False)
            late.test(work,False)
            edge=json.loads((new/'edges.json').read_text())
            last=json.loads((new/'late.json').read_text())
            assert edge['inputs']==edges.inputs() and last['inputs']==late.inputs()
            assert last['line']==304 and last['refused']==1
            assert {(i,a,b) for i,_,a,b,_ in edge['results']}==survivors
            assert {(i,a,b) for i,_,a,b,rc in edge['results'] if not rc}==equivalent|{(304,'or','and')}
        elif survivors!=equivalent:
            if key=='environment':
                from environment_retest import retest
            else:
                from retest import retest
            assert survivors==equivalent|retest(key,work,False)
        e['new_sweeps'][key]=dict(seeded=len(rows),initial_survivors=len(survivors),refused=len(rows)-len(equivalent),
            equivalent=sorted(equivalent),command=inputs['command'],pin=inputs['inputs']['compiler'])
