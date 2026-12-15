from pathlib import Path
import shutil,os,offline
def overlay(dst, adapter=True):
    rust=Path(os.environ["RUST_TREE"]).resolve()
    dst.mkdir(exist_ok=True)
    for item in rust.iterdir():
        if item.name not in ("game",".git") and not (dst/item.name).exists():
            (dst/item.name).symlink_to(item)
    game=dst/"game"
    game.mkdir(exist_ok=True)
    for item in (rust/"game").iterdir():
        if item.name!="mount" and not (game/item.name).exists():
            (game/item.name).symlink_to(item)
    m=game/"mount"
    if not m.exists():
        shutil.copytree(rust/"game/mount",m)
    if adapter:
        a=Path(__file__).parent/"adapter"
        for file in a.glob("*.rs"):
            shutil.copyfile(file,m/"src"/file.name)
        (m/"build.rs").write_text('''fn main(){
    let d=std::env::var("GM_LIB").unwrap();
    println!("cargo:rustc-link-search=native={d}");
    println!("cargo:rustc-link-lib=static=mount");
    println!("cargo:rerun-if-changed={d}/libmount.a");
    println!("cargo:rerun-if-env-changed=GM_LIB");
}''')
    return game
def prepare(tmp,name='integrated'):
    import re
    game=overlay(tmp/name)
    src=game/"mount/src"
    shutil.copyfile(tmp/"abi/api.rs",src/"api.rs")
    codes=re.findall(r'const GM_(\w+)_(F|OP): u32=(\d+)',Path("host.lsrk").read_text())
    codes.append(('RUNS','F',re.search(r'const GM_RUNS: u32=(\d+)',Path('ledger.lsrk').read_text())[1]))
    (src/"codes.rs").write_text("#![allow(dead_code)]\n"+"".join("pub const %s_%s:%s=%s;\n"%(name,kind,"usize" if kind=="F" else "u32",number) for name,kind,number in codes))
    # No production body from the reference remains in the adapter.
    (src/"lifecycle.rs").unlink(missing_ok=True)
    for name in ("windows","channel"):
        tests=(Path(os.environ["RUST_TREE"])/"game/mount/src"/(name+".rs")).read_text()
        with (src/(name+".rs")).open("a") as f:
            f.write("\n"+tests[tests.index("#[cfg(test)]"):])
    return game
if __name__=="__main__":
    prepare(Path(os.environ["TMPDIR"]))

def headless(game):
    # Avoid the desktop-only Greybox binary and Apple FFI export on
    # hosts without metal. The test suite uses its simulation and host.
    for name in ['fixtures','fixtures/greybox','fixtures/greybox/src']:
        loc=game/name
        if loc.is_symlink():
            source=loc.resolve()
            loc.unlink()
            loc.mkdir()
            for item in source.iterdir():
                (loc/item.name).symlink_to(item)
    for name in ['Cargo.toml','src/lib.rs','src/hosted.rs']:
        path=game/'fixtures/greybox'/name
        if not path.is_symlink(): continue
        text=path.read_text()
        path.unlink()
        text=text.replace('default = ["native-window"]','default = []').replace('exact-apple-world.workspace = true','exact-apple-world = { workspace = true, optional = true }')
        text=text.replace('#[cfg(target_vendor = "apple")]','#[cfg(any())]')
        path.write_text(text)
    offline.trim(game)

def stock(tmp):
    game=overlay(tmp/'stock',False)
    headless(game)
    return game

def review(game,which):
    # Append only a child test module. The production sources and every
    # original test body are left intact. The overlay is disposable.
    src=game/'mount/src'
    root=Path(__file__).parent
    with (src/'ledger.rs').open('a') as f:
        f.write('\n#[cfg(test)]\nmod review;\n')
    dst=src/'ledger'
    dst.mkdir(exist_ok=True)
    (dst/'review.rs').write_text((root/'review.rs').read_text()+'\n'+(root/(which+'-review.rs')).read_text())
    shutil.copyfile(root/'review.txt',dst/'review.txt')
