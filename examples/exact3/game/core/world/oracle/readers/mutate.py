"""Count only successful builds refused by a semantic comparison."""
from pathlib import Path
import os
import subprocess

edits = {
    'last': ('for i in 0..<count:', 'for i in 0..<count-1:'),
    'count': ('result=3', 'result=2'),
    'heat': ('result=3', 'result=1'),
    'absent': ('result=result|80', 'result=result|64'),
    'subtree': ('result=result|80', 'result=result|16'),
    'transform': ('result=result|44', 'result=result|40'),
    'pose': ('result=result|44', 'result=result|36'),
    'present': ('result=result|44', 'result=result|12'),
    'alive': ('if (mark&4)==0:', 'if true:'),
    'equality': ('if rows[p+3]==value:', 'if rows[p+3]!=value:'),
    'prior': ('marks[fresh]=marks[fresh]|5', 'marks[fresh]=marks[fresh]|4'),
    'generation': ('report.removed+=1', 'report.removed+=0'),
    'first': ('if end==0: first=i', 'if end==0: first=0'),
    'last_mark': ('end=i+1', 'end=i+2'),
    'init': ('if initial:', 'if false:'),
    'dirty': ('if (m&1)!=0:', 'if (m&8)!=0:'),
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
