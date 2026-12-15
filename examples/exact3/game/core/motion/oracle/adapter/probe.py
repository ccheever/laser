"""Run the same Rust probes through the stock and adapted crates."""
import json
import os
from pathlib import Path
import subprocess
from hits import check

out = Path(os.environ["TMPDIR"])
files = subprocess.check_output(
    ['cargo','build','--offline','--locked','-p','exact-game-core','--message-format=json'],
    text=True)
artifacts = [Path(p) for a in map(json.loads,files.splitlines()) for p in a.get("filenames",[])]
dirs = sorted({str(p.parent) for p in artifacts})
lib, = [p for p in artifacts if p.name == 'libexact_game_core.rlib']
work = out/'panic-probe'
work.mkdir()
env = dict(os.environ,CARGO_PKG_NAME='exact-game-core')
for name in ('refusals','record','bells'):
    subprocess.run(['rustc','--edition','2021','-O','-C','overflow-checks=yes',
                    '-Awarnings','-Lnative='+str(out),'--extern',
                    'exact_game_core='+str(lib), *['-Ldependency='+p for p in dirs],
                    str(out/(name+'.rs')), '-o', str(out/('linked-'+name))],
                   env=env,check=True)
    subprocess.run([out/('linked-'+name)],cwd=work,env=dict(env,MOTION_HITS=str(out/'hits-probe')),check=True)
expected = ['refusals.bin','sampling.wgsl','words.bin','ease.bin','mix.bin','sample.bin','channel.bin']
expected.extend(p.name for p in out.glob('bell_*.bin'))
for name in expected:
    assert (work/name).read_bytes() == (out/name).read_bytes(), name
print(len(expected), 'outputs matched, including', (work/'refusals.bin').stat().st_size//40,
      'Rust panic and precedence cases')
check()
