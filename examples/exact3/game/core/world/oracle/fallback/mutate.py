"""Refuse a change only on a successful call returning a divergent offset."""
from pathlib import Path
import os
import subprocess

here = Path(__file__).resolve().parent
edits = {
    'fallback': {
        'parent': ('parented: parent!=0', 'parented: false'),
        'source': ('prior.as_slice().tail(10*tick)', 'prior.as_slice().tail(0)'),
        'link': ('parent!=index:', 'parent==index:'),
        'root': ('present: true, root: false', 'present: true, root: true'),
        'local': ('result[j]=local.at(j)', 'result[j]=local.at(0)'),
        'clock': ('local[1]=local[1]+one', 'local[1]=local[1]-one'),
        'length': ('input.len%216!=0', 'input.len%215!=0'),
        'child': ('let _=gc_pose_pack(edit dst: result.as_mut_slice(), p: frame.pose)', 'let _=gc_pose_pack(edit dst: result.as_mut_slice(), p: above.pose)'),
    },
    'cost': {
        'walk': ('mask: 0, bit: 28', 'mask: 0, bit: 27'),
        'root_visit': ('if walk.action==2:', 'if walk.action==0:'),
        'step': ('every: false, moved: false', 'every: true, moved: false'),
        'pages': ('pages>64:', 'pages>=64:'),
        'prepared': ('prepared+=1', 'prepared+=2'),
        'detach': ('copies+=c.copies', 'copies+=0'),
        'count': ('marks+=c.writes', 'marks+=c.writes+1'),
        'stamp': ('lane: 1, word: 0x40800000', 'lane: 2, word: 0x40800000'),
    },
}
for suite, cases in edits.items():
    text = Path(suite+'_driver.lsrk').read_text()
    for name, (old, new) in cases.items():
        assert text.count(old) == 1, (name, old)
        Path('changed.lsrk').write_text(text.replace(old, new))
        with Path('change-'+name+'.log').open('w') as stream:
            subprocess.run([os.environ['LASER'], 'build', 'changed.lsrk', '--lean', '--release',
                            '--target=wasm32', '-o', 'changed.wasm'], check=True,
                           stdout=stream, stderr=subprocess.STDOUT)
            subprocess.run(['node', here/'wasm.mjs', suite, 'changed.wasm'], check=True,
                           stdout=stream, stderr=subprocess.STDOUT)
        print('rejected', name, flush=True)
