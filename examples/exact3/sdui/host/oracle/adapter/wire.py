"""Install the frozen wire adapter in a scratch workspace."""
import os,shutil,subprocess
from pathlib import Path
work=Path(os.environ['TMPDIR'])
import sys
sys.path.insert(0,'oracle')
from setup import checkout
ref=checkout('reference').parents[1]
abi=work/'abi'
adapter=Path('vendor/sdui/wire/oracle/adapter')
subprocess.run(['python3',adapter/'setup.py'],check=True)
# Keep the original manifests and lock. All modules link to one generated archive.
src=ref/'sdui/wire/src'
for p in adapter.glob('*.rs'):
    if p.name!='access.rs': shutil.copyfile(p,src/p.name)
lib=src/'lib.rs'
lib.write_text(lib.read_text().replace('name = "wire"','name = "host"').replace('abi/production.rs','abi/host.rs'))
(ref/'sdui/wire/build.rs').write_text('fn main(){println!("cargo:rustc-link-search=native={}/abi",std::env::var("TMPDIR").unwrap());}')
target=ref/'engine/wire/src/budget.rs'
body=(work/'integration/engine/src/budget.rs').read_bytes()
if target.read_bytes()!=body: target.write_bytes(body)
# The host checkpoints the wire image in K and rehydrates the typed
# public view only if K requests rollback. Keep the vendor files frozen.
with (src/'graph.rs').open('a') as f:
    f.write(Path('oracle/adapter/graph_loan.rs').read_text())
