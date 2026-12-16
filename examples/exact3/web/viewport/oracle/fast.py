"""Run only the fixed cases exercised by the selected viewport unit."""
import json,os,re,subprocess,tempfile
from pathlib import Path

def fast():
    d=Path(os.environ['VP_AUDIT'])
    root=Path(os.environ['VP_ROOT'])
    module=d.name
    # Only direct tests can exercise the private draft and release APIs.
    groups={'viewport_bake.lsrk':('bake_code','round2_spans'),
            'viewport_parts.lsrk':('parts','draft','terms','round2_terms')}
    tests=[]
    if module in groups:
        for path in ('parts_tests.lsrk','round2_regressions.lsrk'):
            text=(root/'oracle'/path).read_text()
            for block in re.split(r'(?m)(?=^pub fn test_)',text):
                if any(block.startswith('pub fn test_web_viewport_'+name+'(') for name in groups[module]):
                    tests.append('@export_abi\n'+block)
        assert len(tests)==len(groups[module])
    src=d/'quick.lsrk'
    binary=d/'quick.wasm'
    src.write_text('\n'.join([*(Path(p).read_text() for p in (d/'order').read_text().splitlines()),*tests]))
    subprocess.run([os.environ['LASER'],'build',src,'--target=wasm32','--release','--lean','-o',binary],check=True)
    if tests:
        subprocess.run(['node','-e',"""
const assert=require('node:assert/strict')
const k=new WebAssembly.Instance(new WebAssembly.Module(require('fs').readFileSync(process.argv[1]))).exports
const slot=Number(k.__heap_base.value)
k.memory.grow(1)
const tests=Object.keys(k).filter(n=>n.startsWith('laser_test_web_'))
assert.equal(tests.length,Number(process.argv[2]))
for(const t of tests){
    assert.equal(k[t](slot),0,t)
    assert.equal(new Uint8Array(k.memory.buffer)[slot],1,t)
}""",binary,str(len(tests))],check=True)
        return
    ops={'topology.lsrk':range(8,15),'list.lsrk':range(8),'wire.lsrk':(17,18),
         'rows.lsrk':(15,16),'pointer.lsrk':range(19,22)}.get(module,range(22))
    with tempfile.TemporaryDirectory(dir=d) as tmp:
        cases=Path(tmp)/'oracle'
        cases.mkdir()
        for name in ('vectors','boundaries','color','guards','comparisons'):
            p=root/'oracle'/(name+'.jsonl')
            (cases/p.name).write_text(''.join(line for line in p.open() if json.loads(line)[0] in ops))
        (cases/'fields.tsv').write_bytes((root/'oracle/fields.tsv').read_bytes() if module=='viewport_fields.lsrk' else b'')
        # The name runner always expects at least one field record.
        if not (cases/'fields.tsv').stat().st_size:
            (cases/'fields.tsv').write_text((root/'oracle/fields.tsv').read_text().splitlines()[0]+'\n')
        subprocess.run(['node',root/'oracle/wasm.mjs',binary],cwd=tmp,check=True)

if __name__=='__main__': fast()
