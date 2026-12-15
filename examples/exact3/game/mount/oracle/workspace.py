from pathlib import Path
import shutil,os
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
