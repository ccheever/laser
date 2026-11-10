"""Every coordinate and untouched cache-prefix bit; these are unchecked diagnostics."""
from common import *
import numpy as np

def stats(a,b):
    if a.shape!=b.shape or not np.isfinite(a).all() or not np.isfinite(b).all():raise ValueError('shape/nonfinite')
    e=np.abs(a.astype(np.float64)-b.astype(np.float64))
    return dict(max_abs_error=float(e.max()),mean_abs_error=float(e.mean()),elements=int(e.size))

def f32(p):return np.fromfile(p,dtype='<f4')

def main():
    rows=[]
    for i in range(16):
        d=FIX/str(i);model=f32(d/'model-out.f32');row=dict(layer=i,model_peak=float(np.max(np.abs(model))))
        for mode in ('teacher','chain'):
            tile=f32(d/(mode+'-out.f32bin'));r=stats(tile,model)
            r['incumbent_diagnostic_tolerance_failures']=int(np.sum(np.abs(tile.astype(np.float64)-model)>.002+.0005*np.abs(model)))
            row[mode]=r
            prefix={}
            for name in ('kc','vc'):
                a=np.fromfile(d/(mode+'-'+name+'.f32bin'),dtype='<u2').reshape(8,1024,64)
                b=np.fromfile(d/(name+'.f16'),dtype='<u2').reshape(8,1024,64)
                prefix[name]=int(np.sum(a[:,:1023]!=b[:,:1023]))
            row[mode+'_prefix_bit_differences']=prefix
            assert not sum(prefix.values()),'cache prefix corrupted'
        if (d/'gold-out.f32').exists():
            row['teacher_vs_ordered_reference']=stats(f32(d/'teacher-out.f32bin'),f32(d/'gold-out.f32'))
            row['stage_vs_ordered_reference']={n:stats(f32(d/('teacher-'+n+'.f32bin')),f32(d/('gold-'+n+'.f32'))) for n in ('q','attn','resid','ff','out')}
        rows.append(row)
    tail=stats(f32(Path(str(WORK/'tile-final-norm.f32')+'.chain')),f32(WORK/'model-norm.f32'))
    save(RESULTS/'agreement.json',dict(unchecked=True,position=1023,layers=rows,final_norm=tail))
    for r in rows:print(r['layer'],r['teacher'],r['chain'])
    print('final norm',tail)

if __name__=='__main__':main()
