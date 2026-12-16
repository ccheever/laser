"""Supplement the three-arm vectors with long native text and batch comparisons."""
import check as c
import json

def query_limits():
    src=c.work/'query_limits.lsrk'
    body=c.providers.take('vendor/core-route/vendor/location/codec.lsrk','loc_query_fits')
    assert body in c.providers.canonical()
    src.write_text(body+c.P('oracle/query_limits.lsrk').read_text())
    out=json.loads(c.run(c.laser,'test',src,'--json'))
    c.test_entry(out,src.name)
    assert out['ok'] and out['passed'] and len(out['arms'])==3
    return dict(passed=out['passed'],arms=out['arms'],command=c.stage['commands'][-1])

def compare():
    body=(c.rust/c.pkg/'src/dialogs.rs').read_text()
    start=body.index('let mut open: std::collections::BTreeSet')
    keep=body[start:body.index('\n    }',start)]
    src=c.P('oracle/batches.rs').read_text()
    assert src.count('// RETAIN')==1
    body=(c.rust/c.pkg/'src/covered.rs').read_text()
    start=body.index('let (mut moved, mut made)')
    moved=body[start:body.index('\n    }',start)]
    constants=body[body.index('const KEYED:'):body.index('fn number(')]
    deltas=c.P('oracle/deltas.rs').read_text().replace('// CONSTANTS',constants).replace('// MOVED',moved)
    (c.work/'batches.rs').write_text(src.replace('// RETAIN',keep)+'\n'+deltas)
    c.run('rustc','--edition=2021','-O','batches.rs','-L','abi','-lstatic=routes')
    cases,recognized,retained,changes,whole=map(int,c.run('./batches').split())
    assert cases>=1000000 and changes>=1000000
    return dict(c.stage,seed=1209,cases=cases,recognized=recognized,retained=retained,deltas=changes,epoch_only=whole)

if __name__=='__main__':
    data=c.P('evidence.json')
    report=json.loads(data.read_text())
    r=report['rungs']['2']
    c.test_entry(r['tests'],'suite.lsrk')
    c.test_entry(r['provider_tests'],'packet_tests.lsrk')
    r['extended_native']=compare()
    r['query_limits']=query_limits()
    data.write_text(json.dumps(report,indent=2)+'\n')
