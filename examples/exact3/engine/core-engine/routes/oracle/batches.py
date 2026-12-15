"""Supplement the three-arm vectors with long native text and batch comparisons."""
import check as c
import json

def compare():
    body=(c.rust/c.pkg/'src/dialogs.rs').read_text()
    start=body.index('let mut open: std::collections::BTreeSet')
    keep=body[start:body.index('\n    }',start)]
    src=c.P('oracle/batches.rs').read_text()
    assert src.count('// RETAIN')==1
    (c.work/'batches.rs').write_text(src.replace('// RETAIN',keep))
    c.run('rustc','--edition=2021','-O','batches.rs','-L','abi','-lstatic=routes')
    cases,recognized,retained=map(int,c.run('./batches').split())
    assert cases>=1000000
    return dict(c.stage,seed=1209,cases=cases,recognized=recognized,retained=retained)

if __name__=='__main__':
    data=c.P('evidence.json')
    report=json.loads(data.read_text())
    report['rungs']['2']['extended_native']=compare()
    data.write_text(json.dumps(report,indent=2)+'\n')
