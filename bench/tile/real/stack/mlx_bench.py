"""Measured SUM of sixteen independent pinned joined MLX bench graphs, not a chain."""
from common import *
import ctypes
import time
import numpy as np
import mlx.core as mx
sys.path.insert(0,str(B0/'bench/tile'))
import decode_mlx as base
base.TILE=B0/'bench/tile'

def prepare(layer):
    base.DATA=FIX/str(layer)
    compiled=base.make_layer(True)
    x=base.tensor('x.f32',mx.float32,(1,2048)).astype(mx.float16)
    kc=base.tensor('kc.f16',mx.float16,(1,8,1024,64));vc=base.tensor('vc.f16',mx.float16,(1,8,1024,64))
    y,kc,vc=compiled(x,kc,vc);mx.eval(y,kc,vc)
    return dict(layer=layer,compiled=compiled,x=x,kc=kc,vc=vc,y=y)

def validate(b):
    base.DATA=FIX/str(b['layer']);result={'out':base.check(b['y'],base.read('model-out.f32','f'))}
    for name in ('kc','vc'):
        orig=base.tensor(name+'.f16',mx.float16,(1,8,1024,64))
        prefix=int(mx.sum(b[name][0,:,:1023,:].view(mx.uint16)!=orig[0,:,:1023,:].view(mx.uint16)).item())
        result[name]={'unchanged_prefix_failures':prefix,'failures':prefix}
    # Preserve the incumbent's existing stage checks wherever the independent reference exists.
    if (base.DATA/'gold-norm1.f32').exists():
        debug=base.make_layer(True,debug=True)
        values=debug(b['x'],base.tensor('kc.f16',mx.float16,(1,8,1024,64)),base.tensor('vc.f16',mx.float16,(1,8,1024,64)))
        mx.eval(values)
        for name,a in zip(('norm1','q','attn','resid','norm2','ff'),values[3:]): result[name]=base.check(a,base.read('gold-'+name+'.f32','f'))
    np.array(b['y'].astype(mx.float32)).astype('<f4').tofile(base.DATA/'mlx-out.f32')
    print(json.dumps(dict(kind='mlx_bench_validation',layer=b['layer'],validation=result)),flush=True)
    if any(r['failures'] for r in result.values()):raise RuntimeError('unchanged MLX tolerance failed')

def main():
    banks=[prepare(i) for i in range(16)]
    timer=base.timer_hook();context=timer.tc_install()
    def run_cycle(timed):
        spans=[];sums=[];hosts=[];counts=[]
        for b in banks:
            if timed:timer.tc_begin(context)
            start=time.perf_counter_ns();b['y'],b['kc'],b['vc']=b['compiled'](b['x'],b['kc'],b['vc']);mx.eval(b['y'],b['kc'],b['vc'])
            host=(time.perf_counter_ns()-start)/1000
            if timed:
                values=(ctypes.c_double*2)();count=timer.tc_end(context,values)
                if count<=0:raise RuntimeError('no Metal timestamps')
                spans.append(values[1]*1e6);sums.append(values[0]*1e6);hosts.append(host);counts.append(count)
        return spans,sums,hosts,counts
    try:
        warm=0;start=time.perf_counter()
        while warm<5 or time.perf_counter()-start<.25:run_cycle(False);warm+=1
        before=os.getloadavg();rows=[run_cycle(True) for _ in range(25)]
        print(json.dumps(dict(kind='mlx_sum_bench_graphs',samples_us=[sum(r[0]) for r in rows],layer_samples_us=[r[0] for r in rows],
              device_sum_samples_us=[sum(r[1]) for r in rows],host_samples_us=[sum(r[2]) for r in rows],command_buffer_counts=[sum(r[3]) for r in rows],
              warmup=warm,warmup_min_seconds=.25,runs=25,load_before=before,load_after=os.getloadavg(),unofficial=True,
              activation_dtype='fp16; fp16 KV',weight_dtype='affine Q4 g32, exact Q4_0/Q4_1 repack',
              meaning='measured sum of sixteen distinct teacher-forced bench graphs; no final norm/head')),flush=True)
        for b in banks:validate(b)
    finally:timer.tc_uninstall(context)

if __name__=='__main__':main()
