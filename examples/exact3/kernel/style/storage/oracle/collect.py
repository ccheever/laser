"""Combine results only after every phase completes on the same tools."""
import csv
import json
import hashlib
from driver import c,here


def collect():
    pieces={name:json.loads((c.work/(name+'.json')).read_text())
            for name in ('foundations','combined','focused')}
    report=pieces.pop('combined')
    for item in [report,*pieces.values()]:
        assert not item['failures'] and item['rung1']['native64']['approved']
        for field in ('host','compiler_pin','rust_pin','rustc','compiler_sha256'):
            assert report[field]==item[field],field
    for name,item in pieces.items():
        assert item['rung2']['refused'] and item['rung2']['arms']==c.arms
        assert item['wasm32']['tests']
        for key in ('setup','rung1','rung2','wasm32'):
            report[key][name]=item[key]
    r3=report['rung3']
    assert r3['stock']==r3['overlay'] and r3['skipped_calls'] and r3['regressions']
    assert r3['stock_storage']==r3['integrated_storage']
    rows=list(csv.DictReader((here/'coverage.csv').open()))
    assert len(rows)==len(set(r['rust_path'] for r in rows))==12
    for row in rows:
        path=c.rust/row['rust_path']
        assert len(path.read_bytes().splitlines())==int(row['rust_lines'])
    report['group']='storage'
    report['coverage_sha256']=hashlib.sha256((here/'coverage.csv').read_bytes()).hexdigest()
    report['scope']='Storage rows only. Other groups participate through the combined overlay.'
    (here/'evidence.json').write_text(json.dumps(report,indent=2)+'\n')
    print('passed',r3['overlay'],'bindings',len(r3['skipped_calls']))


if __name__=='__main__':
    collect()
