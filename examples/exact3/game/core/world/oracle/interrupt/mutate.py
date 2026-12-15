"""Count only successful builds refused by a semantic comparison."""
from pathlib import Path
import os
import subprocess

edits = {
    'select': ('seen==ordinal', 'seen==ordinal+1'),
    'slot': ('page+run.first+i==watch.index', 'page+run.first+i==watch.index+1'),
    'before': ('watch.before=rows[p+3]', 'watch.before=value'),
    'after': ('watch.after=value', 'watch.after=rows[p+3]'),
    'duplicate': ('watch.seen+=1', 'watch.seen+=2'),
    'forgotten': ('watch.seen+=1', 'watch.seen+=0'),
    'clear': ('watch.seen=0', 'watch.seen=watch.seen'),
    'hash_argument': ('layout.panic_at<<16', 'layout.panic_at<<17'),
    'early': ('tick==panic_at', 'tick+1==panic_at'),
    'no_panic': ('if panics:', 'if false:'),
    'recovered': ('watch.poison=true', 'watch.poison=false'),
    'read': ('if watch.poison: return GcTwinRead', 'if false: return GcTwinRead'),
    'capture': ('held[i]=rows[i]', 'held[i]=0'),
    'clock': ('high: checkpoint.len, tick: 3', 'high: checkpoint.len, tick: 4'),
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
