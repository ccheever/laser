"""Every-coordinate errors between captured outputs; no inferred pass on refusal."""
import hashlib
import json
import numpy as np
from protocol import HERE,TILE


def stats(a,b):
    e=np.abs(a.astype(np.float64)-b.astype(np.float64))
    return dict(elements=int(a.size),max_abs_error=float(e.max()),mean_abs_error=float(e.mean()),
                rms_error=float(np.sqrt(np.mean(e*e))),finite=bool(np.isfinite(a).all() and np.isfinite(b).all()))


def main():
    fixture=TILE/'.build/real-fixture'
    export=TILE/'.build/real-layer'
    paths=dict(reference=fixture/'gold-out.f32',tile=export/'out.bin',
               mlx=fixture/'mlx-out.f32',llama=fixture/'llama-out.f32')
    arrays={name:np.fromfile(path,dtype='<f4') for name,path in paths.items()}
    assert all(a.size==2048 for a in arrays.values())
    checks={}
    for name in ('tile','mlx','llama'):
        r=stats(arrays[name],arrays['reference'])
        atol,rtol=(.02,.01) if name=='mlx' else (.002,.0005)
        if name=='tile':
            command=json.loads((HERE/'results/real-decode/agreement-7.log.command.json').read_text())
            diagnostic=(HERE/'results/real-decode/agreement-7.log.stderr').read_text()
            lines=[line for line in diagnostic.splitlines() if line.startswith('Error:')]
            r.update(envelope=lines[-1] if lines else 'see compiler agreement log',
                     passed=command['status']==0)
        else:
            errors=np.abs(arrays[name].astype(np.float64)-arrays['reference'])
            bound=atol+rtol*np.abs(arrays['reference'].astype(np.float64))
            r.update(atol=atol,rtol=rtol,failures=int(np.sum(errors>bound)),
                     max_envelope_fraction=float(np.max(errors/bound)))
        checks[name+'_vs_reference']=r
    for name in ('mlx','llama'):
        checks['tile_vs_'+name]=stats(arrays['tile'],arrays[name])
    result=dict(layer=2,cache_position=1023,reference_peak=float(np.max(np.abs(arrays['reference']))),
                comparisons=checks,files={n:dict(path=str(p),sha256=hashlib.sha256(p.read_bytes()).hexdigest())
                                         for n,p in paths.items()})
    (HERE/'results/agreement.json').write_text(json.dumps(result,indent=2)+'\n')
    print(json.dumps(result,indent=2))


if __name__=='__main__':main()
