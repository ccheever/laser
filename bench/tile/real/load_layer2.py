"""Lossless Q/K row conversion and fixtures from the real llama.cpp path."""
import hashlib
import json
from types import SimpleNamespace
import numpy as np
import mlx.core as mx
from paths2 import CAPTURE, FIXTURES, HERE, RESULTS, STAGE, locked
from load_layer import GGUFReader, dequantize, prefix_layer, unpack


def split_rows(t):
    if not t.name.endswith(('attn_q.weight', 'attn_k.weight')):
        return t
    heads = 32 if t.name.endswith('attn_q.weight') else 8
    rows = t.data.reshape(heads, 32, 2, -1)
    data = rows.transpose(0, 2, 1, 3).copy().reshape(t.data.shape)
    # Whole quantized rows move: the inverse must recover every source byte.
    inverse = data.reshape(heads, 2, 32, -1).transpose(0, 2, 1, 3).reshape(t.data.shape)
    assert np.array_equal(inverse, t.data)
    return SimpleNamespace(name=t.name, shape=t.shape, tensor_type=t.tensor_type, data=data)


def stats(a, b):
    e = np.abs(a.astype(np.float64)-b.astype(np.float64))
    return dict(elements=int(e.size), max_abs_error=float(e.max()), mean_abs_error=float(e.mean()))


def read(phase, name, width):
    return np.fromfile(CAPTURE/f'{phase}-{name}.f32', dtype='<f4').reshape(-1, width)


def main():
    reader = GGUFReader(str(STAGE/'models/gguf/Llama-3.2-1B-Instruct-Q4_0.gguf'))
    tensors = {t.name: split_rows(t) for t in reader.tensors}
    old = json.loads((HERE/'results/real-inputs.json').read_text())
    ids = np.fromfile(CAPTURE/'token-ids.i32', dtype='<i4')
    assert ids.tolist() == old['token_ids'], 'real llama tokenizer differs'
    factors = tensors['rope_freqs.weight'].data.astype('<f4')
    inv = np.power(np.float32(500000), -np.arange(32, dtype=np.float32)*np.float32(2/64))/factors
    angles = np.arange(1024, dtype=np.float32)[:, None]*inv[None, :]
    trig = np.concatenate([np.cos(angles), np.sin(angles)], axis=1).astype('<f4')
    # An independently executed corrected MLX prefix quantifies fp16 accumulation
    # differences; the benchmark itself uses the actual model path's states.
    emb = tensors['token_embd.weight']
    x = mx.array(dequantize(emb.data[ids], emb.tensor_type)).astype(mx.float16)
    for i in range(2):
        x = prefix_layer(x, tensors, i, mx.array(trig))
    mlx_input = np.array(x.astype(mx.float32))
    actual_input = np.concatenate([read('prefix', 'l_out-1', 2048), read('decode', 'l_out-1', 2048)])
    records = []
    for layer in range(2, 16):
        dest = FIXTURES/str(layer)
        dest.mkdir(parents=True, exist_ok=True)
        p = f'blk.{layer}.'
        x = read('decode', f'l_out-{layer-1}', 2048)
        x.astype('<f4').tofile(dest/'x.f32')
        # Real Kcur is adjacent-pair order, Vcur is unchanged. The physical
        # attention coordinates may be permuted because Q and K move together.
        for short, name in [('kc', 'Kcur'), ('vc', 'Vcur')]:
            a = np.concatenate([read('prefix', f'{name}-{layer}', 512),
                                read('decode', f'{name}-{layer}', 512)]).reshape(1024, 8, 64)
            if short == 'kc':
                a = a.reshape(1024, 8, 32, 2).transpose(0, 1, 3, 2).reshape(1024, 8, 64)
            a.transpose(1, 0, 2).astype('<f2').tofile(dest/(short+'.f16'))
        for short, long in [('g1', 'attn_norm.weight'), ('g2', 'ffn_norm.weight')]:
            tensors[p+long].data.astype('<f4').tofile(dest/(short+'.f32'))
        for name, parts in [('qkv', ['attn_q', 'attn_k', 'attn_v']), ('o', ['attn_output']),
                            ('gu', ['ffn_gate', 'ffn_up']), ('down', ['ffn_down'])]:
            ts = [tensors[p+s+'.weight'] for s in parts]
            assert all(t.tensor_type.name == 'Q4_0' for t in ts)
            (dest/(name+'.q4')).write_bytes(b''.join(t.data.tobytes() for t in ts))
            packed = [unpack(t) for t in ts]
            for i, ext in enumerate(('packed.u32', 'scales.f16', 'biases.f16')):
                np.concatenate([u[i] for u in packed], axis=0).tofile(dest/(name+'.'+ext))
        trig[-1].tofile(dest/'trig.f32')
        factors.tofile(dest/'rope-factors.f32')
        read('decode', f'l_out-{layer}', 2048).astype('<f4').tofile(dest/'model-out.f32')
        records.append(dict(layer=layer, files={f.name: dict(bytes=f.stat().st_size,
                       sha256=hashlib.sha256(f.read_bytes()).hexdigest())
                       for f in dest.iterdir() if f.is_file()}))
    result = dict(source='pinned llama.cpp real model callback; 1023 prefix + 1 decode',
                  token_ids_equal=True, qk_layout='whole quantized rows adjacent to split-half',
                  corrected_mlx_input_vs_model=stats(mlx_input, actual_input),
                  corrected_mlx_final_input_vs_model=stats(mlx_input[-1], actual_input[-1]),
                  fixture_input_vs_model=stats(np.fromfile(FIXTURES/'2/x.f32', dtype='<f4'), actual_input[-1]),
                  layers=records)
    (RESULTS/'inputs.json').write_text(json.dumps(result, indent=2)+'\n')
    print(json.dumps({k: v for k, v in result.items() if k != 'layers'}, indent=2))


if __name__ == '__main__':
    with locked(RESULTS/'loader-lock.json'):
        main()
