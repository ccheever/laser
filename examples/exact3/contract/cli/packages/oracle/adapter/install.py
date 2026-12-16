"""Install only into the integration copy. Preserve the inline test bytes."""
from pathlib import Path
import hashlib, os, re, shutil

w=Path.cwd()
tree=w/'tree'
assert (tree/'.cli-scratch-copy').exists()
here=Path(__file__).parent
src=Path(os.environ['RUST_TREE'])/'contract/cli/src'
dst=tree/'contract/cli/src'
digest=hashlib.sha256((w/'libcli_k.rlib').read_bytes()).hexdigest()

def replace(name, extra='', marker=None):
    original=(src/name).read_bytes()
    tests=original[original.index(marker):] if marker else b''
    target=dst/name
    target.write_bytes((here/Path(name).name).read_bytes()+extra.encode()+f'\n// {digest}\n'.encode()+tests)
    assert target.read_bytes().endswith(tests)

text=re.search(r'CLI_JSON_HOLDS: Slice\[u8\]=b(".*")',(w/'json_types.lsrk').read_text())[1]
replace('declaration/json.rs',f'\npub(super) const HOLDS: &str = {text};\n',b'#[cfg(test)]')
replace('declaration/permissions.rs')
