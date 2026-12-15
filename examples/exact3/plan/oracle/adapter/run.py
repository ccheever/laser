"""Link the generated Rust API as a separate crate. No changes to tests."""
import os
from pathlib import Path
import shutil
import subprocess

here = Path(__file__).resolve().parent
workspace = Path(os.environ["LANE_ROOT"])/'rust'
work = Path.cwd()
copy = work/'exact3'
shutil.copytree(workspace,copy,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
modules = ['entry','bytes','pool']
bindings = work/'libplan_k_bindings.rlib'
subprocess.run([os.environ['PLAN_RUSTC'],'--crate-type=rlib','--crate-name=plan_k_bindings',
                '--edition=2021','-O','bridgeabi/bridge.rs','-L','native=.',
                '-l','static=bridge','-o',bindings],check=True)
for mod in modules:
    name = f'plan/src/{mod}.rs'
    code = (here/f'{mod}.rs').read_bytes()
    if mod=='pool':
        original = (workspace/name).read_bytes()
        code += original[original.index(b'#[cfg(test)]\nmod tests'): ]
    assert not (copy/name).is_symlink()
    (copy/name).write_bytes(code)
# Replace both generator bodies in the disposable workspace. Their sole
# call site stays collection::generate, which now drives the K job.
build=copy/'plan/build.rs'
original=build.read_text()
account='#[path = "build/account_origin.rs"]\nmod account_origin;\n'
uses='use account_origin::{generate_account_origin, AccountOrigin};\n'
assert original.count(account)==original.count(uses)==1
build.write_text(original.replace(account,'').replace(uses,''))
(copy/'plan/build/account_origin.rs').unlink()
shutil.copyfile(here.parents[1]/'envelopes/oracle/adapter/collection.rs',copy/'plan/build/collection.rs')
for package in ['plan','js/value']:
    for path in (workspace/package/'tests').rglob('*'):
        if path.is_file():
            assert path.read_bytes()==(copy/path.relative_to(workspace)).read_bytes()
assert (copy/'contract/cli/src/manifest/watch.rs').read_bytes() == (workspace/'contract/cli/src/manifest/watch.rs').read_bytes()
print("Replaced Rust modules:", *modules)
