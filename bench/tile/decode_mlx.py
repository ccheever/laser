"""Same synthetic layer with pinned MLX, mx.compile, affine Q4 g32, fp16 activations.

No NumPy dependency: the native serial-reference harness exports typed buffers.
Run from the repository root after decode-bench fixture.
"""
import argparse
import array
import ctypes
import datetime
import importlib.metadata
import json
import math
import os
from pathlib import Path
import statistics
import time
import mlx.core as mx

TILE = Path(__file__).resolve().parent
DATA = TILE / '.build/decode-fixture'
H, F, L, D = 2048, 8192, 1024, 64
ATOL, RTOL = 0.02, 0.01


def read(name, code):
    values = array.array(code)
    values.frombytes((DATA / name).read_bytes())
    return values


def tensor(name, dtype, shape):
    code = {mx.float32: 'f', mx.float16: 'H', mx.uint32: 'I'}[dtype]
    result = mx.array(read(name, code))
    if dtype == mx.float16:
        result = result.view(mx.float16)
    return result.reshape(shape)


def weights(name, n, k):
    result = (tensor(name+'.packed.u32', mx.uint32, (n, k//8)),
              tensor(name+'.scales.f16', mx.float16, (n, k//32)),
              tensor(name+'.biases.f16', mx.float16, (n, k//32)))
    mx.eval(*result)
    return result


def check(got, reference, atol=ATOL, rtol=RTOL):
    actual = got.astype(mx.float32).flatten().tolist()
    if len(actual) != len(reference):
        raise ValueError('Reference shape mismatch')
    errors = [abs(a-b) for a, b in zip(actual, reference)]
    failures = sum(not math.isfinite(a) or e > atol+rtol*abs(b)
                   for a, b, e in zip(actual, reference, errors))
    return dict(checked_elements=len(actual), max_abs_error=max(errors),
                rms_error=math.sqrt(math.fsum(e*e for e in errors)/len(errors)),
                max_envelope_fraction=max(e/(atol+rtol*abs(b)) for e, b in zip(errors, reference)),
                failures=failures, atol=atol, rtol=rtol,
                reference='native CPU serial fp32 std::fma fixture; every output')


def timer_hook():
    timer = ctypes.CDLL(str(TILE / '.build/metal-timestamps.dylib'))
    timer.tc_install.restype = ctypes.c_void_p
    timer.tc_class.argtypes = [ctypes.c_void_p]
    timer.tc_class.restype = ctypes.c_char_p
    timer.tc_begin.argtypes = [ctypes.c_void_p]
    timer.tc_end.argtypes = [ctypes.c_void_p, ctypes.POINTER(ctypes.c_double)]
    timer.tc_uninstall.argtypes = [ctypes.c_void_p]
    return timer


def make_layer(joined, debug=False):
    wqkv, wo, wgu, wd = (weights('qkv', 3072, H), weights('o', H, H),
                         weights('gu', F*2, H), weights('down', H, F))
    g1 = tensor('g1.f32', mx.float32, (H,)).astype(mx.float16)
    g2 = tensor('g2.f32', mx.float32, (H,)).astype(mx.float16)
    # The same precomputed position-1023 trig table as native MSL, outside timing.
    trig = tensor('trig.f32', mx.float32, (2, 32))
    cs, sn = trig[0], trig[1]
    mx.eval(g1, g2, cs, sn)

    def mv(x, weights):
        return mx.quantized_matmul(x, *weights, transpose=True, group_size=32, bits=4)

    def rotary(x, heads):
        x = x.reshape(heads, 64).astype(mx.float32)
        a, b = x[:, :32], x[:, 32:]
        return mx.concatenate((a*cs-b*sn, a*sn+b*cs), axis=-1).astype(mx.float16)

    def layer(x, kc, vc):
        xn = mx.fast.rms_norm(x, g1, 1e-5)
        if joined:
            qkv = mv(xn, wqkv)
            q, k, v = qkv[:, :H], qkv[:, H:H+512], qkv[:, H+512:]
        else:
            q, k, v = (mv(xn, tuple(a[start:end] for a in wqkv))
                       for start, end in ((0, H), (H, H+512), (H+512, H+1024)))
        q, k, v = rotary(q, 32), rotary(k, 8), v.reshape(8, 64)
        kc = mx.slice_update(kc, k.reshape(1, 8, 1, 64), mx.array([L-1], dtype=mx.int32), axes=[2])
        vc = mx.slice_update(vc, v.reshape(1, 8, 1, 64), mx.array([L-1], dtype=mx.int32), axes=[2])
        att = mx.fast.scaled_dot_product_attention(q.reshape(1, 32, 1, 64), kc, vc, scale=.125).reshape(1, H)
        res = mv(att, wo)+x
        n2 = mx.fast.rms_norm(res, g2, 1e-5)
        if joined:
            gu = mv(n2, wgu)
            gate, up = gu[:, :F], gu[:, F:]
        else:
            gate = mv(n2, tuple(a[:F] for a in wgu))
            up = mv(n2, tuple(a[F:] for a in wgu))
        ff = (gate*mx.sigmoid(gate))*up
        out = mv(ff, wd)+res
        if debug:
            return out, kc, vc, xn, q, att, res, n2, ff
        return out, kc, vc

    return mx.compile(layer)


def run_case(joined, timer, context):
    compiled = make_layer(joined)
    x = tensor('x.f32', mx.float32, (1, H)).astype(mx.float16)
    kc = tensor('kc.f16', mx.float16, (1, 8, L, 64))
    vc = tensor('vc.f16', mx.float16, (1, 8, L, 64))
    mx.eval(x, kc, vc)
    # Keep only the current cache alive so MLX can reuse buffers across iterations.
    def run():
        nonlocal kc, vc
        y, kc, vc = compiled(x, kc, vc)
        mx.eval(y, kc, vc)
        return y

    warm = 0
    start = time.perf_counter()
    while warm < 5 or time.perf_counter()-start < .25:
        run()
        warm += 1
    load_before = os.getloadavg()
    gpu, sums, host, counts = [], [], [], []
    for _ in range(25):
        timer.tc_begin(context)
        start = time.perf_counter_ns()
        y = run()
        host.append((time.perf_counter_ns()-start)/1000)
        values = (ctypes.c_double*2)()
        count = timer.tc_end(context, values)
        if count <= 0:
            raise RuntimeError('Metal timestamps unavailable: '+str(count))
        gpu.append(values[1]*1e6)
        sums.append(values[0]*1e6)
        counts.append(count)
    load_after = os.getloadavg()
    validation = {'out': check(y, read('gold-out.f32', 'f'))}
    # Validate the timed graph's caches, including the entire untouched prefix.
    for name, cache, golden in (('kc', kc, 'k'), ('vc', vc, 'v')):
        original = tensor(name+'.f16', mx.float16, (1, 8, L, 64))
        before = cache[0, :, :L-1, :].astype(mx.float32)
        prefix_failures = int(mx.sum(before != original[0, :, :L-1, :].astype(mx.float32)).item())
        val = check(cache[0, :, L-1, :], read('gold-'+golden+'.f32', 'f'))
        val['unchanged_prefix_failures'] = prefix_failures
        validation[name] = val
    # Extra diagnostic graph: observing intermediates may inhibit fusions, so never time it.
    debug = make_layer(joined, debug=True)
    diagnostics = debug(x, tensor('kc.f16', mx.float16, (1, 8, L, 64)),
                        tensor('vc.f16', mx.float16, (1, 8, L, 64)))
    mx.eval(diagnostics)
    for name, got in zip(('norm1', 'q', 'attn', 'resid', 'norm2', 'ff'), diagnostics[3:]):
        validation[name] = check(got, read('gold-'+name+'.f32', 'f'))
    result = dict(kind='mlx_layer', form='joined' if joined else 'separate', dtype='float16',
                  compilation='mx.compile', group_size=32, bits=4, L=L,
                  median_us=statistics.median(gpu), samples_us=gpu, device_sum_samples_us=sums,
                  host_median_us=statistics.median(host), host_samples_us=host,
                  command_buffer_counts=counts, runs=25, warmup=warm, warmup_min_seconds=.25,
                  clock='MTLCommandBuffer GPUStartTime/GPUEndTime span; host separately',
                  load_before=load_before, load_after=load_after, validation=validation,
                  utc=datetime.datetime.now(datetime.timezone.utc).isoformat(), unofficial=True)
    print(json.dumps(result), flush=True)
    if any(v['failures'] or v.get('unchanged_prefix_failures', 0) for v in validation.values()):
        raise RuntimeError('MLX layer CPU reference mismatch')


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--prefill', action='store_true', help='M=512 causal prompt from empty cache')
    parser.add_argument('--form', choices=('separate', 'joined', 'both'), default='both')
    args = parser.parse_args()
    print(json.dumps(dict(kind='mlx_environment', version=importlib.metadata.version('mlx'),
                          metal_version=importlib.metadata.version('mlx-metal'),
                          device=mx.metal.device_info(), load=os.getloadavg(),
                          envelope=dict(atol=ATOL, rtol=RTOL))), flush=True)
    timer = timer_hook()
    context = timer.tc_install()
    print(json.dumps(dict(kind='timestamp_hook', metal_class=timer.tc_class(context).decode())), flush=True)
    try:
        if args.prefill:
            from prefill_mlx import run_prefill
            run_prefill(timer, context)
            return
        for joined in (False, True):
            if args.form == 'both' or args.form == ('joined' if joined else 'separate'):
                run_case(joined, timer, context)
    finally:
        timer.tc_uninstall(context)


if __name__ == '__main__':
    main()
