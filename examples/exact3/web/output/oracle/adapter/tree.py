import shutil
from pathlib import Path

def prepare(rust,work):
    tree=work/'reference'
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    for item in ['web/src/agent_manifest.rs','web/src/output.rs','web/src/output_measure.rs',
                 'web/src/local_delivery.rs','web/src/delivery.rs','web/Cargo.toml','Cargo.lock',
                 'contract/cli/src/agent_manifest.rs','contract/cli/src/faces.rs','contract/cli/src/lib.rs',
                 'contract/cli/Cargo.toml','trust/Cargo.toml','trust/src/lib.rs','delivery/Cargo.toml','delivery/src/lib.rs']:
        if (tree/item).read_bytes()!=(rust/item).read_bytes():
            shutil.copy(rust/item,tree/item)
    return tree
