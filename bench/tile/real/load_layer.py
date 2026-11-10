"""GGUF layer-2 loader and real MLX activation capture, no weight requantization.

The Q4_0-named download has Q4_1 down matrices in layers 0/1. Capture their
outputs with exact affine repacking; select the first entirely-Q4_0 layer (2).
"""
import hashlib
import json
from pathlib import Path
import sys
import numpy as np
import mlx.core as mx
from tokenizers import Tokenizer
from protocol import HERE, STAGE, TILE, locked
sys.path.insert(0,str(STAGE/'llama.cpp/gguf-py'))
from gguf import GGUFReader
from gguf.quants import dequantize

H,F,L,D = 2048,8192,1024,64
LAYER=2
PROMPT='The quick brown fox jumps over the lazy dog. Explain why the sky is blue.\n'


def unpack(tensor):
    block=18 if tensor.tensor_type.name=='Q4_0' else 20
    if tensor.tensor_type.name not in ('Q4_0','Q4_1'):
        raise ValueError('unsupported affine source '+tensor.tensor_type.name)
    b=tensor.data.reshape(-1,block)
    scales=b[:,:2].copy().view('<f2').reshape(-1)
    bias=(-8*scales).astype('<f2') if block==18 else b[:,2:4].copy().view('<f2').reshape(-1)
    qs=b[:,block-16:]
    codes=np.concatenate([qs&15,qs>>4],axis=1).astype(np.uint32)
    packed=np.sum(codes.reshape(-1,4,8) << (4*np.arange(8,dtype=np.uint32)),axis=2,dtype=np.uint32)
    rows,k=map(int,tensor.shape[::-1])
    return packed.reshape(rows,k//8),scales.reshape(rows,k//32),bias.reshape(rows,k//32)


def weights(tensor):
    return tuple(mx.array(a) for a in unpack(tensor))


def mv(x,w):
    return mx.quantized_matmul(x,*w,transpose=True,group_size=32,bits=4)


def rope(x,heads,trig):
    n=x.shape[0]
    v=x.reshape(n,heads,64).astype(mx.float32)
    a,b=v[:,:,:32],v[:,:,32:]
    cs,sn=trig[:n,None,:32],trig[:n,None,32:]
    return mx.concatenate([a*cs-b*sn,a*sn+b*cs],axis=-1).astype(mx.float16)


def prefix_layer(x, tensors, index, trig):
    p=f'blk.{index}.'
    g1=mx.array(tensors[p+'attn_norm.weight'].data).astype(mx.float16)
    g2=mx.array(tensors[p+'ffn_norm.weight'].data).astype(mx.float16)
    n=mx.fast.rms_norm(x,g1,1e-5)
    q=rope(mv(n,weights(tensors[p+'attn_q.weight'])),32,trig)
    k=rope(mv(n,weights(tensors[p+'attn_k.weight'])),8,trig)
    v=mv(n,weights(tensors[p+'attn_v.weight'])).reshape(L,8,64)
    kc=k.transpose(1,0,2)[None]
    vc=v.transpose(1,0,2)[None]
    att=mx.fast.scaled_dot_product_attention(q.transpose(1,0,2)[None],kc,vc,
              scale=.125,mask='causal').transpose(0,2,1,3).reshape(L,H)
    res=mv(att,weights(tensors[p+'attn_output.weight']))+x
    n2=mx.fast.rms_norm(res,g2,1e-5)
    gate=mv(n2,weights(tensors[p+'ffn_gate.weight']))
    up=mv(n2,weights(tensors[p+'ffn_up.weight']))
    out=mv((gate*mx.sigmoid(gate))*up,weights(tensors[p+'ffn_down.weight']))+res
    mx.eval(out)
    return out


def main():
    dest=TILE/'.build/real-fixture'
    dest.mkdir(parents=True,exist_ok=True)
    reader=GGUFReader(str(STAGE/'models/gguf/Llama-3.2-1B-Instruct-Q4_0.gguf'))
    tensors={t.name:t for t in reader.tensors}
    tok=Tokenizer.from_file(str(STAGE/'models/mlx/tokenizer.json'))
    # Fixed raw-text prompt: BOS followed by repeated text, truncated at 1024.
    text=PROMPT*100
    ids=([128000]+tok.encode(text,add_special_tokens=False).ids)[:L]
    assert len(ids)==L
    emb=tensors['token_embd.weight']
    # Dequantize just the selected rows of Q6_K, not the entire vocabulary.
    selected=emb.data[np.array(ids)]
    embeddings=dequantize(selected,emb.tensor_type)
    x=mx.array(embeddings).astype(mx.float16)
    factors=tensors['rope_freqs.weight'].data.astype(np.float32)
    inv=np.power(np.float32(500000),-np.arange(32,dtype=np.float32)*np.float32(2/64))/factors
    angles=np.arange(L,dtype=np.float32)[:,None]*inv[None,:]
    trig=np.concatenate([np.cos(angles),np.sin(angles)],axis=1).astype('<f4')
    table=mx.array(trig)
    for i in range(LAYER):
        x=prefix_layer(x,tensors,i,table)
    mx.eval(x)
    p=f'blk.{LAYER}.'
    g1=mx.array(tensors[p+'attn_norm.weight'].data).astype(mx.float16)
    n=mx.fast.rms_norm(x,g1,1e-5)
    k=rope(mv(n,weights(tensors[p+'attn_k.weight'])),8,table)
    v=mv(n,weights(tensors[p+'attn_v.weight'])).reshape(L,8,64)
    mx.eval(k,v)
    np.array(x[-1].astype(mx.float32)).astype('<f4').tofile(dest/'x.f32')
    np.array(x.astype(mx.float32)).astype('<f4').tofile(dest/'prefix-input.f32')
    np.array(k.transpose(1,0,2)).astype('<f2').tofile(dest/'kc.f16')
    np.array(v.transpose(1,0,2)).astype('<f2').tofile(dest/'vc.f16')
    for short,long in [('g1','attn_norm.weight'),('g2','ffn_norm.weight')]:
        tensors[p+long].data.astype('<f4').tofile(dest/(short+'.f32'))
    for name,parts in [('qkv',['attn_q','attn_k','attn_v']),('o',['attn_output']),
                       ('gu',['ffn_gate','ffn_up']),('down',['ffn_down'])]:
        ts=[tensors[p+s+'.weight'] for s in parts]
        assert all(t.tensor_type.name=='Q4_0' for t in ts)
        (dest/(name+'.q4')).write_bytes(b''.join(t.data.tobytes() for t in ts))
        unpacked=[unpack(t) for t in ts]
        for i,ext in enumerate(('packed.u32','scales.f16','biases.f16')):
            np.concatenate([u[i] for u in unpacked],axis=0).tofile(dest/(name+'.'+ext))
    trig[-1].tofile(dest/'trig.f32')
    factors.astype('<f4').tofile(dest/'rope-factors.f32')
    record=dict(layer=LAYER,prompt_unit=PROMPT,repetitions=100,prompt_text=text,
                token_ids=ids,cache_position=L-1,activation_dtype='MLX fp16, exported fp32 exactly',
                cache='real layer-2 keys/values for the fixed prompt; final position overwritten on invocation',
                rope_theta=500000,epsilon=1e-5,source='GGUF, with lossless Q4_0/Q4_1 to MLX affine g32 repacking',
                files={f.name:dict(bytes=f.stat().st_size,sha256=hashlib.sha256(f.read_bytes()).hexdigest())
                       for f in dest.iterdir() if f.is_file()})
    (HERE/'results/real-inputs.json').write_text(json.dumps(record,indent=2)+'\n')
    print(json.dumps(dict(fixture=str(dest),layer=LAYER,input_max=float(mx.max(mx.abs(x)).item()))))


if __name__=='__main__':
    with locked(HERE/'results/load-layer-lock.json'):
        main()
