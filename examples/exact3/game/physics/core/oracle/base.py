"""Check the newest published base, with a digest lock for detached crates."""
from pathlib import Path
import hashlib,subprocess,sys
root=Path('vendor/base')
snap=(root/'SNAPSHOT').read_text().strip()
published=Path('../../../base')
if (published/'refresh.py').is_file():
    subprocess.run([sys.executable,published/'refresh.py',root],check=True)
    newest=max((published/'snapshot').glob('[0-9][0-9][0-9]'))
    if snap!=newest.name:sys.exit(f'expected snapshot {newest.name}, found {snap}')
lock=Path('oracle/base.sha256').read_text().splitlines()
actual=[f'{hashlib.sha256(p.read_bytes()).hexdigest()}  {p}' for p in sorted(root.rglob('*')) if p.is_file()]
if lock!=actual:sys.exit("vendor/base differs from oracle/base.sha256")
for line in actual:print(line.split('  ')[1],'matches snapshot',snap,flush=True)
