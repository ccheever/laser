import os
from pathlib import Path
import subprocess

source = Path('scene.lsrk').read_text()
seeds = [
    ('table>=63', 'table>=62'),
    ('as_u64(generation)<<32', 'as_u64(generation)<<31'),
    ('n>=2147483648', 'n>2147483648'),
    ('order | SCENE_BACK_GUARDED', 'order & SCENE_BACK_GUARDED'),
]
for index, (old, new) in enumerate(seeds):
    assert old in source
    Path('seed.lsrk').write_text(source.replace(old, new, 1))
    result = subprocess.run([os.environ['LASER'], 'test', 'seed.lsrk'], stdout=subprocess.PIPE,
                            stderr=subprocess.STDOUT, text=True)
    Path(f'seed{index}.log').write_text(result.stdout)
    assert result.returncode and 'fail test_scene_' in result.stdout.lower(), result.stdout
print(len(seeds), 'mutations rejected')
