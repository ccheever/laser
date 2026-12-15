"""Use the pin's profile and dependency versions without unrelated workspace members."""
from pathlib import Path
import os, re, shutil, sys

root = Path(os.environ['RUST_TREE']).resolve()
work = Path(os.environ['EC_WORK'])
work.mkdir(exist_ok=True, parents=True)
if not (work/'apps').exists():
    (work/'apps').symlink_to(root/'apps')
manifest = (root/'Cargo.toml').read_text()
(work/'Cargo.toml').write_text(re.sub(r'members = \[.*?\]', 'members = ["engine/cost","engine/core-cost"]', manifest, flags=re.S))
shutil.copyfile('oracle/Cargo.lock', work/'Cargo.lock')
for name in ('engine/cost', 'engine/core-cost'):
    dest = work/name
    if dest.exists():
        shutil.rmtree(dest)
    shutil.copytree(root/name, dest)
    p = dest/'Cargo.toml'
    p.write_text(re.sub(r'path = "(?!\.\./cost")([^"]+)"',
        lambda m: 'path = "'+str((root/name/m[1]).resolve())+'"',p.read_text()))
examples = work/'engine/cost/examples'
examples.mkdir(exist_ok=True)
shutil.copyfile('oracle/vectors.rs', examples/'ec_vectors.rs')
for item in ['engine/core-link','tools']:
    if not (work/item).exists():
        (work/item).symlink_to(root/item)
seeds=(root/'engine/cost/src/tests.rs').read_text().split('fn seeded_ceiling_and_ratio_growth_are_refused() {')[1].split('\n}')[0]
calls=re.findall(r'((?:calibration|ceiling|law)\(.*?\))\.is_(?:ok|err)\(\)',seeds)
assert len(calls)==17, calls
(examples/'seeds.inc').write_text('{\n'+''.join('record_'+s+';\n' for s in calls)+'}\n')
