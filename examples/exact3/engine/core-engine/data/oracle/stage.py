import os,shutil
from pathlib import Path
from adapter import install

def restore(tree,rust):
    package=tree/'engine/core-engine'
    for f in ('Cargo.lock','engine/core-engine/Cargo.toml','engine/core-engine/src/lib.rs','engine/core-engine/src/data.rs','engine/core-engine/src/ibex_carrier.rs','engine/core-engine/src/data/subscriptions.rs','engine/core-engine/src/state.rs'):
        if (tree/f).read_bytes()!=(rust/f).read_bytes():
            shutil.copy(rust/f,tree/f)
    return package

def patch(tree,rust,tmp):
    package=restore(tree,rust)
    install.bindings(tree,tmp)
    install.install(package)
    os.environ['CE_DATA_LIB']=str(tmp)
if __name__=='__main__':
    target=Path(os.environ['CARGO_TARGET_DIR'])
    patch(target/'data-tree',Path(os.environ['LANE_ROOT'])/'rust',target/'ce-data')
