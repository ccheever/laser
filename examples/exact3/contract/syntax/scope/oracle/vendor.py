"""Reproduce the reachable private K declarations of exact-motion."""
from pathlib import Path
import sys,re,shutil
from join import src,select
base=src.parents[2]/'motion'
dst=src/'vendor/motion'
roots=['motion_slots_take','motion_slots_fill','motion_animation_parse_is_easing']
if '--copy' in sys.argv:
    paths=[base/line for line in (base/'join').read_text().splitlines() if (base/line).is_file() and (base/line).suffix=='.lsrk' and (not line.startswith('vendor/') or line.startswith('vendor/num/'))]
    code=select(paths,roots)
    keys=set(re.findall(r'^(?:pub )?(?:fn|const|record|sum) (\w+)',code,re.M))
    paths=[p for p in paths if keys.intersection(re.findall(r'^(?:pub )?(?:fn|const|record|sum) (\w+)',p.read_text(),re.M))]
    for p in paths:
        t=dst/p.relative_to(base)
        t.parent.mkdir(exist_ok=True,parents=True)
        shutil.copyfile(p,t)
    (dst/'files.txt').write_text(''.join(str(p.relative_to(base))+'\n' for p in paths))
paths=[dst/k for k in (dst/'files.txt').read_text().splitlines()]
code=select(paths,roots)
if '--copy' in sys.argv:(src/'slots.lsrk').write_text(code)
assert code==(src/'slots.lsrk').read_text()
if base.is_dir():
    for path in paths:assert path.read_bytes()==(base/path.relative_to(dst)).read_bytes(),path
