"""Every rotating output vs its real model output and ordered reference."""
import json
import numpy as np
from paths2 import EXPORTS, FIXTURES, RESULTS


def stats(a, b):
    e = np.abs(a.astype(np.float64)-b.astype(np.float64))
    return dict(elements=int(e.size), max_abs_error=float(e.max()), mean_abs_error=float(e.mean()))


def main():
    records = []
    for layer in range(2, 16):
        fixture, export = FIXTURES/str(layer), EXPORTS/str(layer)
        arrays = {n: np.fromfile(fixture/f, dtype='<f4') for n, f in
                  [('model', 'model-out.f32'), ('reference', 'gold-out.f32'),
                   ('mlx', 'mlx-out.f32'), ('llama', 'llama-out.f32')]}
        arrays['tile'] = np.fromfile(export/'out.bin', dtype='<f4')
        assert all(a.size == 2048 and np.isfinite(a).all() for a in arrays.values())
        comparisons = {}
        for name in ('tile', 'mlx', 'llama'):
            for other in ('reference', 'model'):
                r = stats(arrays[name], arrays[other])
                atol, rtol = (.02, .01) if name == 'mlx' else (.002, .0005)
                e = np.abs(arrays[name].astype(np.float64)-arrays[other].astype(np.float64))
                bound = atol+rtol*np.abs(arrays[other].astype(np.float64))
                r.update(atol=atol, rtol=rtol, failures=int(np.sum(e > bound)))
                comparisons[name+'_vs_'+other] = r
        prefixes = {}
        for name in ('kc', 'vc'):
            actual = np.fromfile(export/(name+'.bin'), dtype='<u2').reshape(8, 1024, 64)
            before = np.fromfile(fixture/(name+'.f16'), dtype='<u2').reshape(8, 1024, 64)
            prefixes[name] = int(np.sum(actual[:, :1023] != before[:, :1023]))
        records.append(dict(layer=layer, comparisons=comparisons,
                            tile_untouched_prefix_bit_differences=prefixes,
                            tile_verdict='diagnostics only: layer-2 compiler envelope refuses'))
    (RESULTS/'rotation-agreement.json').write_text(json.dumps(records, indent=2)+'\n')
    print(json.dumps(dict(layers=14,
        comparison_failures=sum(r['failures'] for row in records for r in row['comparisons'].values()),
        tile_prefix_bit_differences=sum(sum(row['tile_untouched_prefix_bit_differences'].values()) for row in records))))
    assert all(not r['failures'] for row in records for r in row['comparisons'].values())
    assert all(not sum(row['tile_untouched_prefix_bit_differences'].values()) for row in records)


if __name__ == '__main__':
    main()
