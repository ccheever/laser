"""Refuse each executable change by a mismatching restored state or tick."""
from pathlib import Path
import os
import subprocess

edits = {
    'generations': ('rows[at]=raw', 'rows[at]=0'),
    'alive': ('rows[at+1]=1', 'rows[at+1]=0'),
    'heat': ('rows[at+2]=raw', 'rows[at+2]=raw+%1'),
    'count': ('rows[at+3]=raw', 'rows[at+3]=raw+%1'),
    'step': ('rows[at+1]=flags|4', 'rows[at+1]=flags'),
    'position': ('rows[at+4]=src.read_u32_le(pos+4)', 'rows[at+4]=raw'),
    'ordinal': ('flags|8|(ordinal<<4)', 'flags|8|(ordinal<<5)'),
    'rotation': ('pos+12+4*j', 'pos+8+4*j'),
    'spin': ('rows[dst+j]=src.read_u32_le(pos+4*j)', 'rows[dst+j]=raw'),
    'runs': ('for index in start..<(start+count):', 'for index in start..<(start+count-1):'),
    'compressed': ('compressed: src[slots[k]+8]==2', 'compressed: false'),
    'resume': ('tick: t-1, n: layout.n', 'tick: t, n: layout.n'),
}
code = Path('reload.lsrk').read_text()
start = code.index('// Closed-game replay of the captured saves.')
base, driver = code[:start], code[start:]
for name, (old, new) in edits.items():
    assert driver.count(old) == 1, (name, old)
    Path('load_mutant.lsrk').write_text(base+driver.replace(old, new))
    with Path(f'load-{name}.log').open('w') as log:
        subprocess.run([os.environ['LASER'], 'build', 'load_mutant.lsrk', '--release', '--lean',
                        '--target=wasm32', '-o', 'load_mutant.wasm'], stdout=log, check=True)
        subprocess.run(['node', str(Path(__file__).with_name('load.mjs')), 'load_mutant.wasm'],
                       stdout=log, check=True)
    print('rejected', name, flush=True)
