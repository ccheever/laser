"""Project K field descriptors to serde's required static names and Rust slots."""
import re
import shutil
from pathlib import Path

def bridge(dst, tmp):
    dst.mkdir(parents=True,exist_ok=True)
    for module in ('lib.rs','native.rs','limits.rs','codec.rs'):
        shutil.copyfile('oracle/adapter/'+module, dst/('mod.rs' if module=='lib.rs' and dst.name=='bridge' else module))
    shutil.copyfile(tmp/'abi/background.rs',dst/'background.rs')
    names = ['TaskConstraints','SyncRegistration']
    with (dst/'fields.rs').open('w') as out:
        for i,name in enumerate(names,1):
            fields=re.search(rf'const BG_FIELDS_{i}: Slice\[u8\]=b"([^"]+)"',Path('codec.lsrk').read_text())[1].split(',')
            slots=', '.join(f'{j} => {field}' for j,field in enumerate(fields,1))
            expected=f'struct {name}'
            short=f'{expected} with {len(fields)} elements'
            print(f'record!({i}, {name}, "{expected}", "{short}", {slots});',file=out)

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
