"""Install only in the isolated integration tree and retain original inline tests."""
from pathlib import Path
import hashlib
import os
import shutil

w=Path.cwd()
tree=w/'tree'
src=Path(os.environ['RUST_TREE'])/'contract/cli/src'
dst=tree/'contract/cli/src'
here=Path(__file__).resolve().parent
assert (tree/'.cli-scratch-copy').exists()
digest=hashlib.sha256(Path('libcli_k.rlib').read_bytes()).hexdigest()
for name,marker in [('modules.rs',b'#[cfg(test)]\nmod tests {'),('shape_schema.rs',b'#[test]\nfn bounded'),('module_events.rs',None)]:
    original=(src/name).read_bytes()
    tests=original[original.index(marker):] if marker else b''
    (dst/name).write_bytes((here/name).read_bytes()+f'\n// {digest}\n'.encode()+tests)
    assert (dst/name).read_bytes().endswith(tests)
(dst/'modules').mkdir(exist_ok=True)
for f in ['store.rs','output.rs','ordered.rs']:
    shutil.copyfile(here/f,dst/'modules'/f)

# Only the isolated test tree gets this wrapper. Every returned Doc
# must correspond to a completed K answer on the calling thread.
if os.environ.get('CLI_MODULE_TRACE'):
    output=dst/'modules/output.rs'
    source=output.read_text()
    assert source.count('pub fn run(')==1
    output.write_text(source.replace('pub fn run(', 'fn run_inner(')+"""
impl Doc {
    pub fn run(self, op: u32, root: u32) -> (Self, u32, u32) {
        let before = cli_k::calls(op);
        let result = self.run_inner(op, root);
        assert_eq!(cli_k::calls(op), before + 1, "missing K answer for op {op}");
        result
    }
}
""")
