import os
from pathlib import Path
import subprocess

source = Path('scene.lsrk').read_text()
seeds = [
    ("p.pending=tables", "p.pending=0"),
    ("if not p.taken: return 2","if not p.taken: return 3"),
    ("i<6 or palette.len==9","i<9 or palette.len==9"),
    ("if facts.tracked:", "if not facts.tracked:"),
    ("return role-1", "return role+1"),
    ("fraction < -0.5", "fraction <= -0.5"),
    ("if integral: return x-scene_nearest(x)", "if integral: return x"),
    ("if rebuild:", "if whole:"),
    ("if size: return (scene_pixel(p: origin+local+extent", "if size: return (scene_pixel(p: local+extent"),
    ("c==237: hi=159", "c==237: hi=191"),
    ("if same: return 0","if not same: return 0"),
    ("field>=2 and","field>2 and"),
    ("1024\n", "2048\n"),
    ("dst.len<state.used", "dst.len+1<state.used"),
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
