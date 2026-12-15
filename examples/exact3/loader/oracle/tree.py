"""Only the copy of the loader in the build directory may be instrumented."""
from pathlib import Path
import os
import shutil

def overlay(name):
    source = Path(os.environ["RUST_TREE"]).resolve()
    work = Path(os.environ["TMPDIR"]).resolve() / name
    if work.is_symlink() or source == work or work in source.parents:
        raise ValueError("The overlay must have its own build directory")
    work.mkdir(exist_ok=True)
    for path in source.iterdir():
        if path.name in {"loader", ".git", "target"}:
            continue
        dest = work/path.name
        if dest.is_symlink():
            if dest.resolve() == path.resolve():
                continue
            dest.unlink()
        if path.is_file():
            shutil.copyfile(path, dest)
        elif not dest.exists():
            dest.symlink_to(path, target_is_directory=True)
    crate = work/"loader"
    if crate.is_symlink():
        raise ValueError("Refusing to edit a symlinked crate")
    if crate.exists():
        shutil.rmtree(crate)
    shutil.copytree(source/"loader", crate)
    return source, work

def stub(examples):
    # Both the traffic vectors and the public cache probes use the pinned Stub.
    tests=(Path(os.environ["RUST_TREE"])/"loader/src/tests.rs").read_text()
    start=tests.index("#[derive(Default)]\npub(super) struct Stub")
    end=tests.index("#[derive(Default)]\nstruct Wire",start)
    (examples/"helpers").mkdir(exist_ok=True)
    (examples/"helpers/stub.rs").write_text(tests[start:end])
