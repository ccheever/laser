"""Use the pin's profile and dependency versions without unrelated members."""
from pathlib import Path
import os, re

root = Path(os.environ['RUST_TREE']).resolve()
work = Path(os.environ['EC_WORK'])
work.mkdir(exist_ok=True, parents=True)

def install(p, data):
    # Keep mtimes of unchanged sources for the release LTO cache.
    p.parent.mkdir(parents=True, exist_ok=True)
    if not p.is_file() or p.read_bytes()!=data:
        p.write_bytes(data)

for name in ['apps','engine/core-link','tools']:
    p = work/name
    p.parent.mkdir(exist_ok=True)
    if p.is_symlink() and p.resolve()!=(root/name).resolve():
        p.unlink()
    if not p.exists():
        p.symlink_to(root/name)

manifest = (root/'Cargo.toml').read_text()
install(work/'Cargo.toml', re.sub(r'members = \[.*?\]', 'members = ["engine/cost","engine/core-cost"]', manifest, flags=re.S).encode())
install(work/'Cargo.lock', Path('oracle/Cargo.lock').read_bytes())
for name in ('engine/cost', 'engine/core-cost'):
    for src in (root/name).rglob('*'):
        if not src.is_file():
            continue
        target = work/src.relative_to(root)
        data = src.read_bytes()
        if src == root/name/'Cargo.toml':
            data = re.sub(r'path = "(?!\.\./cost")([^"]+)"',
                lambda m: 'path = "'+str((root/name/m[1]).resolve())+'"',data.decode()).encode()
        install(target, data)
examples = work/'engine/cost/examples'
install(examples/'ec_vectors.rs', Path('oracle/vectors.rs').read_bytes())
seeds=(root/'engine/cost/src/tests.rs').read_text().split('fn seeded_ceiling_and_ratio_growth_are_refused() {')[1].split('\n}')[0]
calls=re.findall(r'((?:calibration|ceiling|law)\(.*?\))\.is_(?:ok|err)\(\)',seeds)
assert len(calls)==17, calls
install(examples/'seeds.inc', ('{\n'+''.join('record_'+s+';\n' for s in calls)+'}\n').encode())
