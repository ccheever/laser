"""Exhaustive format equality after row conversion, over all rotating layers."""
import json
import numpy as np
import mlx.core as mx
from paths2 import RESULTS, STAGE, locked
from load_layer import GGUFReader, dequantize, unpack
from load_layer2 import split_rows


def main():
    reader = GGUFReader(str(STAGE/'models/gguf/Llama-3.2-1B-Instruct-Q4_0.gguf'))
    records = []
    for source in reader.tensors:
        parts = source.name.split('.')
        if parts[0] != 'blk' or not 2 <= int(parts[1]) <= 15 or source.tensor_type.name != 'Q4_0':
            continue
        t = split_rows(source)
        packed, scales, biases = unpack(t)
        upstream = dequantize(t.data, t.tensor_type).reshape(scales.shape[0], -1)
        blocks = t.data.reshape(-1, 18)
        codes = np.concatenate([blocks[:, 2:] & 15, blocks[:, 2:] >> 4], axis=1).astype(np.int32)
        exact = (scales.reshape(-1, 1).astype(np.float32)*(codes-8)).reshape(upstream.shape)
        assert np.isfinite(scales).all() and np.isfinite(biases).all()
        assert np.array_equal(exact, upstream)
        got = mx.dequantize(mx.array(packed), mx.array(scales.astype(np.float32)),
                            mx.array(biases.astype(np.float32)), group_size=32, bits=4)
        mx.eval(got)
        assert np.array_equal(np.array(got), exact)
        records.append(dict(name=t.name, weights=int(exact.size), max_abs_error=0,
                            upstream_f32_equal=True, mlx_f32_equal=True))
    result = dict(tensors=records, total_weights=sum(r['weights'] for r in records),
                  layers=14, claim='exhaustive observed equality, not a loader proof')
    (RESULTS/'format-check.json').write_text(json.dumps(result, indent=2)+'\n')
    print(json.dumps(dict(tensors=len(records), total_weights=result['total_weights'], max_abs_error=0)))


if __name__ == '__main__':
    with locked(RESULTS/'format-check-lock.json'):
        main()
