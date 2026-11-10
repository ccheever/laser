"""Resident distinct-layer MLX decode, using the pinned joined graph unchanged."""
import argparse
import ctypes
import json
import os
import statistics
import sys
import time
import numpy as np
import mlx.core as mx
from paths2 import FIXTURES, TILE
sys.path.insert(0, str(TILE))
import decode_mlx as base


def prepare(layer):
    base.DATA = FIXTURES/str(layer)
    compiled = base.make_layer(True)
    x = base.tensor('x.f32', mx.float32, (1, 2048)).astype(mx.float16)
    kc = base.tensor('kc.f16', mx.float16, (1, 8, 1024, 64))
    vc = base.tensor('vc.f16', mx.float16, (1, 8, 1024, 64))
    y, kc, vc = compiled(x, kc, vc)
    mx.eval(y, kc, vc)
    return dict(layer=layer, compiled=compiled, x=x, kc=kc, vc=vc, y=y)


def validate(b):
    base.DATA = FIXTURES/str(b['layer'])
    validation = {'out': base.check(b['y'], base.read('gold-out.f32', 'f'))}
    for name, golden in [('kc', 'k'), ('vc', 'v')]:
        original = base.tensor(name+'.f16', mx.float16, (1, 8, 1024, 64))
        before = b[name][0, :, :1023, :].astype(mx.float32)
        prefix = int(mx.sum(before != original[0, :, :1023, :].astype(mx.float32)).item())
        val = base.check(b[name][0, :, 1023, :], base.read('gold-'+golden+'.f32', 'f'))
        val['unchanged_prefix_failures'] = prefix
        validation[name] = val
    debug = base.make_layer(True, debug=True)
    diagnostic = debug(b['x'], base.tensor('kc.f16', mx.float16, (1, 8, 1024, 64)),
                       base.tensor('vc.f16', mx.float16, (1, 8, 1024, 64)))
    mx.eval(diagnostic)
    for name, got in zip(('norm1', 'q', 'attn', 'resid', 'norm2', 'ff'), diagnostic[3:]):
        validation[name] = base.check(got, base.read('gold-'+name+'.f32', 'f'))
    np.array(b['y'].astype(mx.float32)).astype('<f4').tofile(base.DATA/'mlx-out.f32')
    print(json.dumps(dict(kind='mlx_bank_validation', layer=b['layer'], validation=validation)), flush=True)
    if any(v['failures'] or v.get('unchanged_prefix_failures', 0) for v in validation.values()):
        raise RuntimeError('MLX layer CPU reference mismatch')


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('regime', choices=('repeated', 'rotating'))
    args = parser.parse_args()
    banks = [prepare(i) for i in (range(2, 16) if args.regime == 'rotating' else [2])]
    timer = base.timer_hook()
    context = timer.tc_install()
    next_bank = 0

    def run():
        nonlocal next_bank
        b = banks[next_bank % len(banks)]
        next_bank += 1
        b['y'], b['kc'], b['vc'] = b['compiled'](b['x'], b['kc'], b['vc'])
        mx.eval(b['y'], b['kc'], b['vc'])
        return b

    try:
        warm, start = 0, time.perf_counter()
        while warm < 5 or time.perf_counter()-start < .25 or next_bank % len(banks):
            run()
            warm += 1
        next_bank = 0
        gpu, sums, host, counts, layers = [], [], [], [], []
        before = os.getloadavg()
        for _ in range(28):
            timer.tc_begin(context)
            start = time.perf_counter_ns()
            b = run()
            host.append((time.perf_counter_ns()-start)/1000)
            values = (ctypes.c_double*2)()
            count = timer.tc_end(context, values)
            if count <= 0:
                raise RuntimeError('Metal timestamps unavailable')
            gpu.append(values[1]*1e6)
            sums.append(values[0]*1e6)
            counts.append(count)
            layers.append(b['layer'])
        print(json.dumps(dict(kind='mlx_layer', regime=args.regime, samples_us=gpu,
                  device_sum_samples_us=sums, host_samples_us=host, median_us=statistics.median(gpu),
                  command_buffer_counts=counts, sample_layers=layers, warmup=warm, runs=28,
                  warmup_min_seconds=.25, activation_dtype='fp16', weight_dtype='affine Q4 g32',
                  load_before=before, load_after=os.getloadavg(), unofficial=True)), flush=True)
        for b in banks:
            validate(b)
    finally:
        timer.tc_uninstall(context)


if __name__ == '__main__':
    main()
