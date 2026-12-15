"""Build the pinned core-eval service using its own module ordering."""
from pathlib import Path
import os,json,hashlib

def build(work,run):
    root=Path('vendor/engine/core-eval')
    snapshot=json.loads((root/'snapshot.json').read_text())
    modules=(root/'modules').read_text().split()
    names=['modules',*modules,'oracle/wasm.js']
    assert set(names)==set(snapshot['sha256'])
    for name in names:
        assert hashlib.sha256((root/name).read_bytes()).hexdigest()==snapshot['sha256'][name],name
    parts=[]
    ver=max(p.name for p in Path('../../base/snapshot').iterdir() if p.name.isdigit())
    for name in modules:
        body=(root/name).read_bytes()
        s=body.decode()
        if name.startswith('vendor/base/'):
            assert body==(Path('../../base/snapshot')/ver/name[12:]).read_bytes(),name
            print('core-eval',name,'matches base',ver,flush=True)
            s=s.replace('@export_abi\n','')
        parts.append(s)
    k=work/'ce.lsrk'
    k.write_text('\n'.join(parts)+'\n')
    laser=os.environ['LASER']
    info=dict(snapshot=snapshot['commit'],files=len(modules),sha256=hashlib.sha256(k.read_bytes()).hexdigest())
    for target in ['native64','wasm32']:
        result=json.loads(run(laser,'verify',k,'--target='+target,'--lean','--json'))
        assert result['ok'] and result['lean_certify_ok']
        a=result['lean_approved_sites']
        info[target]=dict(approved=a,residual=result['lean_total_sites']-a)
        args=['--static-lib',work/'libce.a','--emit-abi',work] if target=='native64' else [
              '--wasm-ld-arg','-zstack-size=1048576','-o',work/'ce.wasm']
        run(laser,'build',k,'--target='+target,'--release','--lean',*args)
        print(target,info[target],flush=True)
    return info
