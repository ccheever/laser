"""Pinned MLX graph, with b1's corrected rows and actual model-path inputs."""
import argparse
import sys
import numpy as np
import mlx.core as mx
from paths2 import FIXTURES, TILE
sys.path.insert(0, str(TILE))
import decode_mlx as base


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('layer', type=int, default=2, nargs='?')
    args = parser.parse_args()
    base.DATA = FIXTURES/str(args.layer)
    compiled = base.make_layer(True)
    x = base.tensor('x.f32', mx.float32, (1, 2048)).astype(mx.float16)
    kc = base.tensor('kc.f16', mx.float16, (1, 8, 1024, 64))
    vc = base.tensor('vc.f16', mx.float16, (1, 8, 1024, 64))
    out, k, v = compiled(x, kc, vc)
    mx.eval(out, k, v)
    np.array(out.astype(mx.float32)).astype('<f4').tofile(base.DATA/'mlx-out.f32')
    sys.argv = [sys.argv[0], '--form', 'joined']
    base.main()


if __name__ == '__main__':
    main()
