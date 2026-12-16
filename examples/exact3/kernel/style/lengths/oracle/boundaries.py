"""Reproduce the sample survivors against new private boundary tests."""
import csv
import json
import run
import faults
from focus import focus


def verify(c):
    checks = (run.here/'boundaries.lsrk').read_text()
    marker = '\n// Length boundary cases.\n'
    body = focus(run.code()+marker,marker,checks)
    folder = c.work/'lengths-boundaries'
    folder.mkdir(exist_ok=True,parents=True)
    control = folder/'control.lsrk'
    control.write_text(body+'\n'+checks)
    result = json.loads(c.run(c.laser,'test',control,'--json'))
    assert result['arms']==c.arms and result['passed']>0
    passed = result['passed']
    wasm = folder/'control.wasm'
    proof = json.loads(c.run(c.laser,'build',control,'--lean','--target=wasm32','-o',wasm,'--json'))
    assert proof['ok'] and proof['verification_mode']=='lean4'
    node = json.loads(c.run('node','oracle/wasm.mjs',wasm))
    assert len(node)==passed

    # Clone only the affected callers for each independent fault.
    # Run every affected test as a single boolean entry per fault.
    refused = []
    code = control.read_text()
    variants = []
    with (run.here/'boundaries.tsv').open() as stream:
        for i,(file,line,old,new) in enumerate(csv.reader(stream,delimiter='\t')):
            actual = (run.here.parent/file).read_text().splitlines()[int(line)-1]
            assert old in actual and body.count(old)==1 and old!=new,(file,line,old)
            cloned,names = faults.independent(code,('b'+str(i),old,new),body)
            calls = [v+'()' for k,v in names.items() if k.startswith('test_ks_len')]
            assert calls
            variants.append(cloned+'\n@export_abi\nfn test_ks_len_variant_'+str(i)
                            +'() -> bool:\n\tfacets fuel\n\treturn '+' and '.join(sorted(calls))+'\n')
            refused.append(dict(file=file,line=line,original=old,change=new))
    path = folder/'negative.lsrk'
    path.write_text(code+'\n'+'\n'.join(variants))
    result = json.loads(c.run(c.laser,'test',path,'--json',rejected=True))
    assert result['arms']==c.arms and result['passed']==passed
    tests = result['entries'][0]['tests']
    failed = [t['name'] for t in tests if t['status']=='failed']
    assert set(failed)=={'test_ks_len_variant_'+str(i) for i in range(len(refused))},failed
    return dict(passed=passed,arms=c.arms,wasm=node,refused=refused)


if __name__=='__main__':
    import check
    print(verify(check))
