"""Count only successful builds refused by a semantic comparison."""
from pathlib import Path
import os
import subprocess

edits = {
    'layout': ('3334942488141017407', '3334942488141017406'),
    'entity': ('8465162159729457626', '8465162159729457625'),
    'shape': ('kind: 14)', 'kind: 13)'),
    'allocator': ('column: part+6', 'column: part+5'),
    'holes': ('args[4]=1', 'args[4]=0'),
    'step': ('value=gc_twin_step(flags)', 'value=flags'),
    'heat': ('value=rows[at+2]', 'value=rows[at+3]'),
    'column': ('if column==1: return false', 'if column==1: return true'),
    'span': ('length=0\n\t\t\tcount+=1', 'length=0\n\t\t\tcount+=2'),
    'pose': ('bits: 0x40000000)', 'bits: 0x40400000)'),
    'rotation': ('bits: as_u64(rows[base+i])', 'bits: as_u64(rows[base])'),
    'plain': ('compress: compact, content_bytes:', 'compress: false, content_bytes:'),
}
source = Path('wire.lsrk').read_text()
for name, (old, new) in edits.items():
    assert source.count(old) == 1, (name, old)
    Path('wire_mutant.lsrk').write_text(source.replace(old, new))
    with Path(f'wire-{name}.log').open('w') as log:
        subprocess.run([os.environ['LASER'], 'build', 'wire_mutant.lsrk', '--release', '--lean',
                        '--target=wasm32', '-o', 'wire_mutant.wasm'], stdout=log, check=True)
        subprocess.run(['node', str(Path(__file__).with_name('wire.mjs')), 'wire_mutant.wasm'],
                       stdout=log, check=True)
    print('rejected', name, flush=True)
