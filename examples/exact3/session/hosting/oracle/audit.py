"""Check the original Rust inputs and reproduce the exact scratch overlay."""
import os
from pathlib import Path
import shutil
import tempfile
from adapter.install import install


def audit(work,build):
    stock=Path(os.environ["RUST_TREE"])
    changed={"session/src/hosts.rs","session/src/hosts/journal.rs","session/src/hosts/replay.rs"}
    sources={str(path.relative_to(stock)) for path in (stock/"session").rglob("*.rs")
             if "target" not in path.parts}
    actual={name for name in sources if (stock/name).read_bytes()!=(work/name).read_bytes()}
    assert actual==changed,actual
    with tempfile.TemporaryDirectory(dir=build) as tmp:
        root=Path(tmp)
        files=changed|{"Cargo.lock","session/Cargo.toml"}
        for name in files:
            (root/name).parent.mkdir(parents=True,exist_ok=True)
            shutil.copyfile(stock/name,root/name)
        install(root,build)
        for path in root.rglob("*"):
            if path.is_file():
                name=path.relative_to(root)
                assert path.read_bytes()==(work/name).read_bytes(),name
    return dict(unchanged_rust=len(sources-changed),changed=sorted(changed),
                adapter_reproduced=True)
