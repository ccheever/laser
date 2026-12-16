"""Project K field descriptors to serde's required static names and Rust slots."""
import re
import shutil
from pathlib import Path

def bridge(dst, tmp):
    dst.mkdir(parents=True,exist_ok=True)
    for module in ('lib.rs','native.rs','limits.rs','codec.rs'):
        shutil.copyfile('oracle/adapter/'+module, dst/('mod.rs' if module=='lib.rs' and dst.name=='bridge' else module))
    shutil.copyfile(tmp/'abi/background.rs',dst/'background.rs')
    fields = {int(i): names.split(',') for i,names in re.findall(
        r'const BG_FIELDS_(\d+): Slice\[u8\]=b"([^"]+)"', Path('codec.lsrk').read_text())}
    # An overlong identifier is passed as a prefix which is already
    # longer than any field that could be requested by the descriptor.
    assert max(len(field.encode()) for group in fields.values() for field in group)<64
    with (dst/'fields.rs').open('w') as out:
        def slots(i):
            return ', '.join(f'{j} => {field}' for j,field in enumerate(fields[i],1))
        for i,name in enumerate(['TaskConstraints','SyncRegistration','HeadlessWakeBudget','AccountSchedule'],1):
            expected = f'struct {name}'
            short = f'{expected} with {len(fields[i])} elements'
            print(f'record!({i}, {name}, "{expected}", "{short}", {slots(i)});',file=out)
        print('variants! {',file=out)
        for i,name in enumerate(fields[5],6):
            expected=f'struct variant WakeOutcome::{name}'
            size=len(fields[i])
            short=f'{expected} with {size} element'+('s' if size!=1 else '')
            print(f'    {i-5} => {name}({i}, "{expected}", "{short}", {slots(i)})',file=out)
        print('}',file=out)

def workspace(rust, tree):
    # Mirror Cargo's relative paths. The package and manifests are private
    # copies. Other crates and platform sources stay read-only inputs.
    parent = rust
    for component in ('modules', 'packages', 'background'):
        tree.mkdir(parents=True,exist_ok=True)
        for path in parent.iterdir():
            if path.name in (component, '.git', 'target'):
                continue
            if path.is_dir():
                (tree/path.name).symlink_to(path, target_is_directory=True)
            else:
                shutil.copyfile(path, tree/path.name)
        parent = parent/component
        tree = tree/component
    shutil.copytree(parent, tree, symlinks=True, ignore=shutil.ignore_patterns('.git','target'))
