import csv,json,os,subprocess,tempfile
from pathlib import Path
import check as c
import runtime,runtime_sweep,sweep

def cases():
    for name in runtime.parts:
        for row in csv.DictReader(open('oracle/'+name+'.tsv'),delimiter='\t'):
            if row['result']=='SURVIVED': yield row

def inputs():
    return {k:sweep.digest(Path('oracle')/k) for k in ('wasm.js','owner.js','owner_guards.py','owner-audit.json')}

def verify():
    data=json.loads(Path('oracle/owner-guards.json').read_text())
    assert data['inputs']==inputs() and data['refused']==list(cases())
    return len(data['refused'])

def write_tests():
    (c.work/'owner.js').write_text(Path('oracle/wasm.js').read_text().split('function replay(')[0]+Path('oracle/owner.js').read_text())

def main():
    runtime_sweep.verify()
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as temp:
        c.work=Path(temp)
        source=runtime.stage()
        # Check the cursor before the addition. At u32::MAX a terminal
        # increment would overflow. Exercise the invariant on a short loan.
        marker='\n\t\tstart=end+1\n\treturn false'
        assert source.count(marker)==1
        source=source.replace(marker,'\n\t\tif end>=log.len: return true'+marker)
        (c.work/'dispatch.lsrk').write_text(source)
        write_tests()
        for row in [None,*cases()]:
            if row:
                old=Path(row['file']).read_text().splitlines()[int(row['line'])-1]
                assert old.strip()==row['source'] and source.count(old)==1
                new=old.replace(row['was'],row['became'],1)
                if row['was'] in ('or','and'): new=old.replace(' '+row['was']+' ',' '+row['became']+' ',1)
                assert new!=old
                (c.work/'dispatch.lsrk').write_text(source.replace(old,new))
            c.run([c.laser,'build','dispatch.lsrk','--release','--lean','--target=wasm32','-o','dispatch.wasm','--json'])
            out=c.run(['node','owner.js','dispatch.wasm'],fail=row is not None)
            if row:
                assert 'AssertionError' in out or 'RuntimeError' in out
                print(row['file'],row['line'],'refused',flush=True)
        Path('oracle/owner-guards.json').write_text(json.dumps(dict(inputs=inputs(),refused=list(cases())),indent=2)+'\n')
if __name__=='__main__': main()
