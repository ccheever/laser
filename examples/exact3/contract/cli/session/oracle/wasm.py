import os
import re
import subprocess
import sys
from pathlib import Path

def commands(path, js):
    tests=re.findall(r'pub fn (test_cli_\w+)\(',path.read_text())
    args=[x for t in tests for x in ['--wasm-export','laser_'+t]]
    for export in ('put','get','snapshot','clear'):
        args+=['--wasm-export','laser_cli_overlay_'+export]
    for export in ('cache_acquire','cache_transfer','probe_cache_size'):
        args+=['--wasm-export','laser_cli_'+export]
    build=[os.environ['LASER'],'build',path.name,'--lean','--release','--target=wasm32','--wasm-ld-arg','-zstack-size=524288',*args,'-o','replay.wasm']
    return build,['node',js,'replay.wasm',*tests]


if __name__=='__main__':
    build,replay=commands(Path(sys.argv[1]),Path(__file__).with_suffix('.js'))
    subprocess.run(build,check=True)
    subprocess.run(replay,check=True,timeout=12)
