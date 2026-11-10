"""External agreement and unchanged compiler envelope on true activations."""
import json
import os
import numpy as np
from paths2 import B1, EXPORTS, FIXTURES, HERE, PYTHON, RESULTS, STAGE, locked, run
from load_layer2 import stats


def main():
    fixture, export = FIXTURES/'2', EXPORTS/'2'
    env = dict(os.environ, CARGO_TARGET_DIR=str(STAGE/'target'))
    driver = next(s.split('=', 1)[1] for s in (RESULTS/'export-2.log').read_text().splitlines()
                  if s.startswith('driver='))
    with locked(RESULTS/'external-check-lock.json'):
        run([driver, export/'plan.json', 'validate'], RESULTS/'tile-check.jsonl', env=env)
        run([PYTHON, HERE/'mlx2.py', '2'], RESULTS/'mlx-check.jsonl', env=env)
        run([B1/'single-llama', fixture], RESULTS/'llama-check.jsonl', env=env)
    run([STAGE/'target/release/examples/layer_export', fixture, export, '--check-existing'],
        RESULTS/'envelope.log', env=env, check=False)
    paths = dict(model=fixture/'model-out.f32', reference=fixture/'gold-out.f32',
                 tile=export/'out.bin', mlx=fixture/'mlx-out.f32', llama=fixture/'llama-out.f32')
    arrays = {n: np.fromfile(p, dtype='<f4') for n, p in paths.items()}
    assert all(a.size == 2048 and np.isfinite(a).all() for a in arrays.values())
    checks = {}
    for name in ('reference', 'tile', 'mlx', 'llama'):
        r = stats(arrays[name], arrays['model'])
        atol, rtol = (.02, .01) if name == 'mlx' else (.002, .0005)
        e = np.abs(arrays[name].astype(np.float64)-arrays['model'])
        bound = atol+rtol*np.abs(arrays['model'].astype(np.float64))
        r.update(atol=atol, rtol=rtol, failures=int(np.sum(e > bound)),
                 max_envelope_fraction=float(np.max(e/bound)))
        checks[name+'_vs_model'] = r
    for name in ('tile', 'mlx', 'llama'):
        checks[name+'_vs_reference'] = stats(arrays[name], arrays['reference'])
    result = dict(external_model='llama.cpp b7999 actual model graph, adjacent-pair RoPE',
                  comparisons=checks, tile_envelope=(RESULTS/'envelope.log.stderr').read_text(),
                  reference_peak=float(np.max(np.abs(arrays['reference']))))
    (RESULTS/'external-agreement.json').write_text(json.dumps(result, indent=2)+'\n')
    print(json.dumps(result, indent=2))
    assert all(r.get('failures', 0) == 0 for r in checks.values()), 'external mismatch: stop'


if __name__ == '__main__':
    main()
