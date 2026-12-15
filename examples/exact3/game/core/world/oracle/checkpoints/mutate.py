"""Count only successful builds refused by a semantic comparison."""
from pathlib import Path
import os
import subprocess

edits = {
    'position': ('held[at]=tick', 'held[at]=tick+1'),
    'capture': ('held[at+5+i]=rows[i]', 'held[at+5+i]=0'),
    'restore': ('rows[j]=held[at+5+j]', 'rows[j]=rows[j]'),
    'future': ('if held[at]>=tick:', 'if held[at]<tick:'),
    'early': ('tick==ticks*3/4', 'tick==ticks*3/4-1'),
    'interval': ('tick%every==0', 'tick%(every+1)==0'),
    'repeat': ('again+=1', 'again+=2'),
    'clock': ('tick: tick+1)\n\t\tif hash!=input', 'tick: tick)\n\t\tif hash!=input'),
    'skip': ('count+=1\n\t\t\taction=1', 'count+=0\n\t\t\taction=1'),
    'wrong_hash': ('digests[tick]=hash', 'digests[tick]=hash^1'),
    'alias': ('let at=index*(5+rows.len)', 'let at=index*(4+rows.len)'),
    'last': ('if tick<seen:', 'if tick+1<seen:'),
}
source = Path('driver.lsrk').read_text()
for name, (old, new) in edits.items():
    assert source.count(old) == 1, (name, old)
    Path('mutant.lsrk').write_text(source.replace(old, new))
    with Path(f'{name}.log').open('w') as log:
        subprocess.run([os.environ['LASER'], 'build', 'mutant.lsrk', '--release', '--lean',
                        '--target=wasm32', '-o', 'mutant.wasm'], stdout=log, check=True)
        subprocess.run(['node', str(Path(__file__).with_name('wasm.mjs')), 'mutant.wasm'],
                       stdout=log, check=True)
    print('rejected', name, flush=True)
