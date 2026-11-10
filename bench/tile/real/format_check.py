"""Exhaustively check the layer's repack against pinned upstream dequantization."""
import json
import sys
import numpy as np
import mlx.core as mx
from protocol import HERE,STAGE,TILE,locked
from load_layer import unpack
sys.path.insert(0,str(STAGE/'llama.cpp/gguf-py'))
from gguf import GGUFReader
from gguf.quants import dequantize


def main():
    reader=GGUFReader(str(STAGE/'models/gguf/Llama-3.2-1B-Instruct-Q4_0.gguf'))
    records=[]
    with locked(HERE/'results/format-check-lock.json'):
        for t in reader.tensors:
            if not t.name.startswith('blk.2.') or t.tensor_type.name!='Q4_0':continue
            packed,scales,biases=unpack(t)
            upstream=dequantize(t.data,t.tensor_type).reshape(scales.shape[0],-1)
            block=t.data.reshape(-1,18)
            raw=block[:,2:]
            codes=np.concatenate([raw&15,raw>>4],axis=1).astype(np.int32)
            exact=(scales.reshape(-1,1).astype(np.float32)*(codes-8)).reshape(upstream.shape)
            assert np.isfinite(scales).all() and np.isfinite(biases).all()
            assert np.array_equal(upstream,exact)
            mlx=mx.dequantize(mx.array(packed),mx.array(scales.astype(np.float32)),
                              mx.array(biases.astype(np.float32)),group_size=32,bits=4)
            mx.eval(mlx)
            got=np.array(mlx)
            assert np.array_equal(got,exact)
            records.append(dict(name=t.name,weights=int(exact.size),blocks=int(scales.size),
                                negative_scales=int(np.sum(scales<0)),upstream_f32_equal=True,
                                mlx_f32_equal=True,max_abs_error=float(np.max(np.abs(got-exact)))))
    result=dict(tensors=records,total_weights=sum(r['weights'] for r in records),
                claim='exhaustive observed f32 value equality, not a newly proved loader theorem')
    (HERE/'results/format-check.json').write_text(json.dumps(result,indent=2)+'\n')
    print(json.dumps(result,indent=2))


if __name__=='__main__':main()
