import os
from pathlib import Path
import subprocess

from join import src, modules
pieces={m:(src/(m+".lsrk")).read_text() for m in modules}
deps={"pixel_grid":["pixel_grid_tests"], "walk_stub":["vendor/base/text","reorder_payload"],
      "entry_index":["revision"], "presented_stack":["revision"], "reorder_payload":["vendor/base/text"]}
seeds = [
    ('version<1 or version>3','version<1 or version>2'),
    ('if start>end or end>size:', 'if start>end:'),
    ('b"invalid base64 padding"', 'b"invalid base64 digit"'),
    ('dst[p+j]=doc[i+j+2]', 'dst[p+j]=doc[i+j+1]'),
    ("slots[at]=scene_entry_order(as_u64(i))+1", "slots[at]=scene_entry_order(as_u64(i))+2"),
    ("if native or as_u32(rows[i+1])!=0", "if as_u32(rows[i+1])!=0"),
    ("p.pending=tables", "p.pending=0"),
    ("if not p.taken: return 2","if not p.taken: return 3"),
    ("i<6 or palette.len==9","i<9 or palette.len==9"),
    ("if facts.tracked:", "if not facts.tracked:"),
    ("return role-1", "return role+1"),
    ("fraction < -0.5", "fraction <= -0.5"),
    ("if integral: return x-scene_nearest(x)", "if integral: return x"),
    ("if rebuild:", "if whole:"),
    ("if size: return (scene_pixel(p: origin+local+extent", "if size: return (scene_pixel(p: local+extent"),
    ("return base_validate(raw)==as_u64(raw.len)", "return true"),
    ("if same: return 0","if not same: return 0"),
    ("field>=2 and","field>2 and"),
    ("SCENE_REORDER_DROP_MAX_PAYLOAD_BYTES: u64=1024", "SCENE_REORDER_DROP_MAX_PAYLOAD_BYTES: u64=2048"),
    ("dst.len<state.used", "dst.len+1<state.used"),
    ('table>=63', 'table>=62'),
    ('as_u64(generation)<<32', 'as_u64(generation)<<31'),
    ('n>=2147483648', 'n>2147483648'),
    ('order | SCENE_BACK_GUARDED', 'order & SCENE_BACK_GUARDED'),
]
for index, (old, new) in enumerate(seeds):
    module=next(m for m in modules if old in pieces[m])
    source="\n".join(pieces[m] for m in ["types"]+deps.get(module,[])+[module])
    if module=="exgl": source=Path('replay.lsrk').read_text()
    assert old in source, old
    Path('seed.lsrk').write_text(source.replace(old, new, 1))
    result = subprocess.run([os.environ['LASER'], 'test', 'seed.lsrk'], stdout=subprocess.PIPE,
                            stderr=subprocess.STDOUT, text=True)
    Path(f'seed{index}.log').write_text(result.stdout)
    assert result.returncode and 'fail test_scene_' in result.stdout.lower(), result.stdout
print(len(seeds), 'mutations rejected')
