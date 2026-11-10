"""Existing MLX joined decode arm with real GGUF-equivalent g32 weights."""
import sys
import numpy as np
import mlx.core as mx
from protocol import TILE
sys.path.insert(0,str(TILE))
import decode_mlx as base


def main():
    base.DATA=TILE/'.build/real-fixture'
    # Capture the same non-debug graph used by run_case for cross-arm errors.
    compiled=base.make_layer(True)
    x=base.tensor('x.f32',mx.float32,(1,2048)).astype(mx.float16)
    kc=base.tensor('kc.f16',mx.float16,(1,8,1024,64))
    vc=base.tensor('vc.f16',mx.float16,(1,8,1024,64))
    out,k,v=compiled(x,kc,vc)
    mx.eval(out,k,v)
    np.array(out.astype(mx.float32)).astype('<f4').tofile(base.DATA/'mlx-out.f32')
    sys.argv=[sys.argv[0],'--form','joined']
    base.main()


if __name__=='__main__':main()
