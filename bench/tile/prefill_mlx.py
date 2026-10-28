"""M=512 branch of decode_mlx: same weights, full causal prompt, empty cache."""
import ctypes
import datetime
import json
import os
import statistics
import time
import mlx.core as mx
import decode_mlx as base
M, H, F = 512, 2048, 8192


def make_layer(debug=False):
    wq, wo, wg, wd = (base.weights('qkv', 3072, H), base.weights('o', H, H),
                       base.weights('gu', 2*F, H), base.weights('down', H, F))
    g1 = base.tensor('g1.f32', mx.float32, (H,)).astype(mx.float16)
    g2 = base.tensor('g2.f32', mx.float32, (H,)).astype(mx.float16)
    trig = base.tensor('trig.f32', mx.float32, (M, 64))
    cs, sn = trig[:, None, :32], trig[:, None, 32:]
    mx.eval(g1, g2, cs, sn)

    def mm(x, w):
        return mx.quantized_matmul(x, *w, transpose=True, group_size=32, bits=4)

    def rope(x, heads):
        x = x.reshape(M, heads, 64).astype(mx.float32)
        a, b = x[:, :, :32], x[:, :, 32:]
        return mx.concatenate((a*cs-b*sn, a*sn+b*cs), axis=-1).astype(mx.float16)

    def layer(x):
        n1 = mx.fast.rms_norm(x, g1, 1e-5)
        qkv = mm(n1, wq)
        q = rope(qkv[:, :H], 32)
        k = rope(qkv[:, H:H+512], 8).transpose(1, 0, 2)[None]
        v = qkv[:, H+512:].reshape(M, 8, 64).transpose(1, 0, 2)[None]
        # Evaluated returned K/V are all 512 cache positions; no prefix exists.
        att = mx.fast.scaled_dot_product_attention(q.transpose(1, 0, 2)[None], k, v,
                    scale=.125, mask='causal').transpose(0, 2, 1, 3).reshape(M, H)
        res = mm(att, wo)+x
        n2 = mx.fast.rms_norm(res, g2, 1e-5)
        gu = mm(n2, wg)
        ff = (gu[:, :F]*mx.sigmoid(gu[:, :F]))*gu[:, F:]
        out = mm(ff, wd)+res
        if debug:
            return out, k, v, n1, q, att, res, n2, ff
        return out, k, v
    return mx.compile(layer)


def run_prefill(timer, context):
    base.DATA = base.TILE/'.build/prefill-fixture'
    compiled = make_layer()
    x = base.tensor('x.f32', mx.float32, (M, H)).astype(mx.float16)
    mx.eval(x)
    def run():
        result = compiled(x)
        mx.eval(result)
        return result
    run()  # Compile and allocate before conditioning.
    if os.environ.get('LASER_TILE_CONDITIONER'):
        condition = ctypes.CDLL(os.environ['LASER_TILE_CONDITIONER'])
        condition.tc_prefill_condition.argtypes = [ctypes.c_char_p]
        condition.tc_prefill_condition(os.environ['LASER_TILE_CONDITION_SOURCE'].encode())
    warm, start = 0, time.perf_counter()
    while warm < 5 or time.perf_counter()-start < .25:
        run()
        warm += 1
    before = os.getloadavg()
    gpu, sums, host, counts = [], [], [], []
    for _ in range(25):
        timer.tc_begin(context)
        start = time.perf_counter_ns()
        out, kc, vc = run()
        host.append((time.perf_counter_ns()-start)/1000)
        values = (ctypes.c_double*2)()
        count = timer.tc_end(context, values)
        if count <= 0:
            raise RuntimeError('Metal timestamps unavailable')
        gpu.append(values[1]*1e6)
        sums.append(values[0]*1e6)
        counts.append(count)
    after = os.getloadavg()
    validation = {'out': base.check(out, base.read('gold-out.f32', 'f'))}
    for name, got in (('kc', kc), ('vc', vc)):
        ref = base.tensor('gold-'+name+'.f16', mx.float16, (8, M, 64))
        validation[name] = base.check(got, ref.astype(mx.float32).flatten().tolist())
    debug = make_layer(debug=True)(x)
    mx.eval(debug)
    for name, got in zip(('norm1', 'q', 'attn', 'resid', 'norm2', 'ff'), debug[3:]):
        validation[name] = base.check(got, base.read('gold-'+name+'.f32', 'f'))
    print(json.dumps(dict(kind='mlx_prefill_layer', M=M, L=M, dtype='fp16',
          quantization='affine Q4 g32, numerically equivalent weights; 20 bytes/block',
          median_us=statistics.median(gpu), samples_us=gpu, device_sum_samples_us=sums,
          host_samples_us=host, command_buffer_counts=counts, warmup=warm,
          warmup_min_seconds=.25, load_before=before, load_after=after, validation=validation,
          utc=datetime.datetime.now(datetime.timezone.utc).isoformat(), unofficial=True)), flush=True)
    if any(v['failures'] for v in validation.values()):
        raise RuntimeError('MLX prefill reference mismatch')
