"""Validated GGUF bindings. Q4_1 conversion is trusted and UNPROVED, never requantized."""
from common import *
import copy
import numpy as np
sys.path.insert(0,str(B0/'llama.cpp/gguf-py'))
from gguf import GGUFReader
from gguf.quants import dequantize
from load_layer import unpack
from load_layer2 import split_rows

SHAPES={'attn_q':(2048,2048),'attn_k':(2048,512),'attn_v':(2048,512),
        'attn_output':(2048,2048),'ffn_gate':(2048,8192),'ffn_up':(2048,8192),'ffn_down':(8192,2048)}
GROUPS={'qkv':['attn_q','attn_k','attn_v'],'o':['attn_output'],'gu':['ffn_gate','ffn_up'],'down':['ffn_down']}

def validate(t, shape, fmt):
    if tuple(map(int,t.shape)) != shape or t.tensor_type.name != fmt:
        raise ValueError(f'{t.name}: expected {fmt}{shape}, got {t.tensor_type.name}{tuple(t.shape)}')
    block={'Q4_0':18,'Q4_1':20,'F32':4}[fmt]
    expected=int(np.prod(shape))*block//(32 if fmt!='F32' else 1)
    if t.data.nbytes!=expected: raise ValueError(f'{t.name}: payload bytes')
    if fmt=='F32' and not np.isfinite(t.data).all(): raise ValueError(f'{t.name}: nonfinite')
    if fmt!='F32':
        b=t.data.reshape(-1,block)
        if not np.isfinite(b[:,:2].copy().view('<f2')).all(): raise ValueError(f'{t.name}: nonfinite scale')
        if fmt=='Q4_1' and not np.isfinite(b[:,2:4].copy().view('<f2')).all(): raise ValueError(f'{t.name}: nonfinite bias')

def read(phase,name,width):
    return np.fromfile(WORK/'capture'/f'{phase}-{name}.f32',dtype='<f4').reshape(-1,width)

def main():
    reader=GGUFReader(str(MODEL));ts={t.name:split_rows(t) for t in reader.tensors}
    ids=np.fromfile(WORK/'capture/token-ids.i32',dtype='<i4')
    assert ids.tolist()==json.loads((HERE.parent/'results/real-inputs.json').read_text())['token_ids']
    factors=ts['rope_freqs.weight'].data.astype('<f4');validate(ts['rope_freqs.weight'],(32,),'F32')
    inv=np.power(np.float32(500000),-np.arange(32,dtype=np.float32)*np.float32(2/64))/factors
    angle=np.float32(1023)*inv
    trig=np.concatenate([np.cos(angle),np.sin(angle)]).astype('<f4')
    validate(ts['output_norm.weight'],(2048,),'F32')
    ts['output_norm.weight'].data.astype('<f4').tofile(WORK/'final-gain.f32')
    read('decode','result_norm',2048).astype('<f4').tofile(WORK/'model-norm.f32')
    canonical=json.loads((WORK/'canonical/plan.json').read_text());plans=[];records=[];trusted=[]
    for layer in range(16):
        dest=FIX/str(layer);dest.mkdir(parents=True,exist_ok=True);prefix=f'blk.{layer}.'
        for name,shape in SHAPES.items():
            fmt='Q4_1' if layer<2 and name=='ffn_down' else 'Q4_0'
            validate(ts[prefix+name+'.weight'],shape,fmt)
        x=read('decode',f'l_out-{layer-1}',2048) if layer else read('decode','embd',2048)
        x.astype('<f4').tofile(dest/'x.f32')
        for short,name in [('g1','attn_norm'),('g2','ffn_norm')]:
            t=ts[prefix+name+'.weight'];validate(t,(2048,),'F32');t.data.astype('<f4').tofile(dest/(short+'.f32'))
        for short,name in [('kc','Kcur'),('vc','Vcur')]:
            a=np.concatenate([read('prefix',f'{name}-{layer}',512),read('decode',f'{name}-{layer}',512)]).reshape(1024,8,64)
            if short=='kc': a=a.reshape(1024,8,32,2).transpose(0,1,3,2).reshape(1024,8,64)
            assert np.isfinite(a).all()
            a.transpose(1,0,2).astype('<f2').tofile(dest/(short+'.f16'))
        for group,names in GROUPS.items():
            tensors=[ts[prefix+name+'.weight'] for name in names]
            (dest/(group+'.q4')).write_bytes(b''.join(t.data.tobytes() for t in tensors))
            arrays=[unpack(t) for t in tensors]
            for j,ext in enumerate(('packed.u32','scales.f16','biases.f16')):
                np.concatenate([a[j] for a in arrays],axis=0).tofile(dest/(group+'.'+ext))
            if layer<2 and group=='down':
                t=tensors[0];dense=dequantize(t.data,t.tensor_type).astype('<f4')
                assert dense.shape==(2048,8192) and np.isfinite(dense).all()
                # Independent affine decoding checks every value; this is evidence, not a proof.
                b=t.data.reshape(-1,20);d=b[:,:2].copy().view('<f2').astype('<f4');m=b[:,2:4].copy().view('<f2').astype('<f4')
                q=np.concatenate([b[:,4:]&15,b[:,4:]>>4],axis=1).astype('<f4')
                assert np.array_equal(dense.reshape(-1,32),d*q+m)
                dense.tofile(dest/'down.f32');trusted.append(dict(tensor=t.name,source='Q4_1',target='F32',elements=int(dense.size),proof='UNPROVED trusted host binding'))
        trig.tofile(dest/'trig.f32');factors.tofile(dest/'rope-factors.f32')
        read('decode',f'l_out-{layer}',2048).astype('<f4').tofile(dest/'model-out.f32')
        # Canonical plans were checked by the crate. Per-bank rebinding and stack aliases are trusted.
        plan=copy.deepcopy(canonical)
        for decl in plan['buffers']:
            name=decl['name'];path=dest/(name+('.f16' if name in ('kc','vc') else '.q4' if name in GROUPS else '.f32'))
            if name=='down' and layer<2:path=dest/'down.f32';decl['bytes']=2048*8192*4
            if not path.exists():path.write_bytes(Path(decl['path']).read_bytes())
            assert path.stat().st_size==decl['bytes'],(layer,name)
            decl['path']=str(path)
        if layer<2:
            plan['stages'][5]['source']=str(WORK/'canonical/dense-down.metal');plan['stages'][5]['entry']='stack_dense_down'
            plan['stages'][5]['bindings'][0]['bytes']=2048*8192*4
        save(dest/'plan.json',plan);plans.append(str(dest/'plan.json'))
        records.append(dict(layer=layer,projections={name:ts[prefix+name+'.weight'].tensor_type.name for name in SHAPES},files={p.name:dict(bytes=p.stat().st_size,sha256=sha(p)) for p in dest.iterdir() if p.is_file()}))
    save(WORK/'plans.json',dict(plans=plans,final_gain=str(WORK/'final-gain.f32'),output=str(WORK/'tile-final-norm.f32')))
    save(RESULTS/'loader.json',dict(source_model_sha256=sha(MODEL),position=1023,token_ids_equal=True,trusted_unproved=trusted,layers=records,final_gain_sha256=sha(WORK/'final-gain.f32')))
    print(json.dumps(dict(layers=16,trusted_unproved=trusted)))

if __name__=='__main__': main()
