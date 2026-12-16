"""K-only differential replay in a disposable copy made by kmutate."""
from pathlib import Path
import os, subprocess
source = [Path('vendor/base/006/text.lsrk').read_text()]
source.append(Path('vendor/base/006/checksum.lsrk').read_text())
source += [Path(name+'.lsrk').read_text() for name in Path('order').read_text().split()]
source.append(Path('oracle/test.lsrk').read_text())
source.append(Path('oracle/edges.lsrk').read_text())
# Lines starting with '#' are compared only through the adapter.
vectors = [v for v in Path('oracle/vectors.txt').read_text().splitlines() if not v.startswith('#')]
for i, vector in enumerate(vectors):
    source.append(f'pub fn test_vector_{i}() -> bool:\n\treturn {vector}\n')
Path('tests.lsrk').write_text('\n'.join(source))
subprocess.run([os.environ['LASER'],'build','tests.lsrk','--target=wasm32','--dev','--lean','--wasm-ld-arg','-zstack-size=1048576'],check=True)
subprocess.run(['node','oracle/wasm.js'],check=True,timeout=15)
