"""Test K native dispatch against calls held across stock Native::sync."""
from pathlib import Path
import hashlib, json, sys, tempfile
from shared_check import d,laser,log,run,stock
import report

def check(root, mode):
    rows=Path('oracle/slots.txt').read_text()
    if not mode:
        assert rows==stock('slots')
    src=Path('shared/native.lsrk')
    (root/'native.lsrk').write_bytes(src.read_bytes())
    client=root/'client.lsrk'
    body=Path('oracle/slots_client.lsrk').read_text()
    for i,row in enumerate(rows.splitlines()):
        body+=f'\npub fn test_call_{i}() -> bool:\n\tfacets fuel\n\treturn slot_case({row})\n'
    client.write_text(body)
    tests=report.tests(run(laser,'test',client,'--json'),client)
    assert tests['passed']==body.count('pub fn test_') and len(rows.splitlines())==30
    if mode=='shared/native': return
    proof={}
    for target in ('native64','wasm32'):
        v=json.loads(run(laser,'verify',client,'--lean','--target='+target,'--json'))
        assert v['ok'] and v['lean_certify_ok']
        a,t=v['lean_approved_sites'],v['lean_total_sites']
        proof[target]=dict(approved=a,residual=t-a,functions=v['total_fns'])
    run(laser,'build',client,'--release','--lean','--target=wasm32','-o',root/'client.wasm')
    wasm=int(run('node','oracle/wasm.js',root/'client.wasm'))
    assert wasm==tests['passed']
    print('Native slots',len(rows.splitlines()),'vectors',tests,'Wasm',wasm,proof)
    if not mode:
        out=d/'evidence.json'
        evidence=json.loads(out.read_text())
        evidence['commands'].extend(log)
        evidence['native_slots']=dict(module=str(src),sha256=hashlib.sha256(src.read_bytes()).hexdigest(),
                                      vectors=len(rows.splitlines()),tests=tests,wasm=wasm,lean=proof)
        out.write_text(json.dumps(evidence,indent=2)+'\n')

if __name__=='__main__':
    mode=sys.argv[1] if len(sys.argv)>1 else ''
    if mode=='shared/native':
        with tempfile.TemporaryDirectory(dir=d) as root: check(Path(root),mode)
    else:
        root=d/'slots'
        root.mkdir(exist_ok=True)
        check(root,mode)
