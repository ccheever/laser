"""Check the shared files and independently regenerate both Unicode tables."""
from pathlib import Path
import os
import subprocess

snapshots = sorted(Path('../../base/snapshot').glob('[0-9][0-9][0-9]'))
assert snapshots, 'run from the crate in an Exact3 checkout'
for file in sorted(Path('vendor/base').glob('*.lsrk')):
    matches = [p.name for p in snapshots if (p/file.name).exists()
               and file.read_bytes()==(p/file.name).read_bytes()]
    print(file,'matches',matches)
    assert snapshots[-1].name in matches, file
scratch=Path(os.environ['EA_BUILD'])
def generate(name):
    out=scratch/name
    subprocess.run(['rustc','--edition=2021','-O','oracle/'+name+'.rs','-o',out],check=True)
    return subprocess.check_output([out],text=True)
text=Path('vendor/base/text.lsrk').read_text().splitlines()
for line in generate('unicode').splitlines():
    assert line in text, line[:20]
escapes=generate('printable')
assert 'const GM_ESCAPES: Slice[u8]=b"'+escapes+'"' in Path('vendor/manifest/quote.lsrk').read_text().splitlines()
print('verified Unicode case, property and escape tables')
