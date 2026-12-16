"""Run the two surviving selection faults, plus the nonterminating binary search."""
import json,os,subprocess,tempfile
from pathlib import Path
import check as c
from steer_audit import stage
from sweep import digest

def run():
    old=c.work
    try:
        with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as temp:
            c.work=Path(temp)
            src=stage('selection')
            tests=Path('oracle/selection.js').read_text()
            tests=tests.replace('loan(3,8),loan(3),selected','loan(3,8),buffer(4,4),selected').split('assert.deepEqual(pick()')[0]
            tests+='''assert.equal(pick(),4)
offset=base
assert.equal(call("overflow_probe",8),absent)
assert.equal(call("tier_error",4,text("x"),buffer(50)),42n)
'''
            (c.work/'extra.js').write_text(Path('oracle/wasm.js').read_text().split('function replay(')[0]+tests)
            src+="""
@export_abi
pub fn lo_dispatch_overflow_probe()->u64:
    facets fuel
    var w:FixedArray[u64,33]=fixed_new()
    w[18]=0xffffffff
    var ids:FixedArray[u64,1]=fixed_new()
    var ranges:FixedArray[u64,2]=fixed_new()
    ranges[0]=1
    ranges[1]=1
    var publications:FixedArray[u64,4]=fixed_new()
    var after:FixedArray[u64,2]=fixed_new()
    return lo_dispatch_publications(w:w.as_slice(),text:b"",ids:ids.as_slice(),members:ids.as_slice(),ranges:ranges.as_slice(),edit publications:publications.as_mut_slice(),edit after:after.as_mut_slice())
""".replace('    ','\t')
            out={}
            for line,a,b in [(0,'',''),(29,'count>0xffffffff','false'),(41,'ids.len or selected','ids.len and selected'),(98,'low<high','low<=high')]:
                changed=src
                if line:
                    row='\n'.join(Path('selection.lsrk').read_text().splitlines()[line-3:line+1])
                    assert row.count(a)==1 and src.count(row)==1
                    changed=src.replace(row,row.replace(a,b))
                (c.work/'extra.lsrk').write_text(changed)
                c.run([c.laser,'build','extra.lsrk','--release','--lean','--target=wasm32','-o','extra.wasm','--json'])
                try:
                    result=subprocess.run(['node','extra.js','extra.wasm'],cwd=c.work,capture_output=True,text=True,timeout=5)
                    if not line: assert not result.returncode,result.stderr
                    else: assert result.returncode and 'AssertionError' in result.stderr,result.stderr
                    out[str(line)]='refused' if line else 'pass'
                except subprocess.TimeoutExpired:
                    assert line==98
                    out[str(line)]='timeout (5s)'
            return dict(results=out,script=digest(Path(__file__)))
    finally: c.work=old

if __name__=='__main__':
    print(run())
