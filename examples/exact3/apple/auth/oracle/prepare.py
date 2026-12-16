from pathlib import Path
import os, shutil

tree = Path(os.environ["RUST_TREE"]).resolve() if os.environ.get("RUST_TREE") else None
work = Path(os.environ["CARGO_TARGET_DIR"]).resolve() / "apple_auth"
work.mkdir(parents=True,exist_ok=True)

def overlay(name):
    assert tree is not None and (tree/"apple/auth/Cargo.toml").is_file()
    root = work/name
    for base,skip in [("", "apple"),("apple","auth")]:
        folder=root/base
        folder.mkdir(parents=True,exist_ok=True)
        for p in (tree/base).iterdir():
            if p.name in (skip, ".git", "target"): continue
            dst=folder/p.name
            if base=="apple" and p.name=="account-origin":
                if dst.is_symlink(): dst.unlink()
                elif dst.exists(): shutil.rmtree(dst)
                shutil.copytree(p,dst)
                continue
            if not dst.is_symlink(): dst.symlink_to(p)
            assert Path(os.readlink(dst)) == p
    dst=root/"apple/auth"
    if dst.exists(): shutil.rmtree(dst)
    shutil.copytree(tree/"apple/auth",dst)
    return dst

def original():
    crate=overlay("original")
    (crate/"examples").mkdir(exist_ok=True)
    shutil.copytree("oracle/inputs",crate/"examples/inputs")
    adapter=crate/'examples/adapter'
    shutil.copytree("oracle/adapter",adapter)
    sheet=adapter/'sheet.rs'
    sheet.write_text(sheet.read_text().replace('#[no_mangle]',''))
    # Exercise the pinned Security bodies on both hosts. Only the Apple
    # framework declarations are replaced by the recording host.
    native=(tree/'apple/auth/src/security.rs').read_text()
    start=native.index('/// A Core Foundation object')
    end=native.index('#[cfg(test)]\nmod tests')
    (crate/'examples/inputs/native.inc').write_text(native[start:end])
    for p in Path("oracle").glob("*.rs"):
        shutil.copy2(p,crate/"examples"/p.name)
    return crate

if __name__=="__main__": original()
