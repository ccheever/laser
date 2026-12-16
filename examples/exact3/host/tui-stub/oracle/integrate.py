from pathlib import Path
import os, shutil

def replace_between(src,begin,end,body):
    a=src.index(begin)
    b=src.index(end,a+len(begin))
    return src[:a]+body+"\n\n"+src[b:]

def install(crate,tmp,groups):
    src=crate/"src"
    lib=src/"lib.rs"
    lib.write_text(lib.read_text()+'\n#[allow(unused_imports)]\nmod tui_abi { include!(env!("TUI_ABI")); }\n')
    os.environ["TUI_ABI"] = str(tmp/"joined.rs")
    (crate/"build.rs").write_text("""
fn main() {
    let path=std::env::var("TUI_ABI").unwrap();
    let dir=std::path::Path::new(&path).parent().unwrap();
    println!("cargo:rustc-link-search=native={}",dir.display());
    println!("cargo:rustc-link-lib=static=joined");
    println!("cargo:rerun-if-changed={}/libjoined.a",dir.display());
}
""")
    from runpy import run_path
    surface = run_path("surface/oracle/adapter/install.py")
    surface["install_surface"](src, replace_between)
    surface["install_wire"](src)
    for name in groups:
        installer=Path(name, "oracle/adapter/install.py")
        if name != "surface" and installer.is_file():
            run_path(str(installer))["install"](src, replace_between)
    with (crate/"examples/harvest.rs").open("a") as out:
        out.write('\n#[allow(unused_imports)] mod tui_abi { include!(env!("TUI_ABI")); }\n')
    shutil.copyfile("oracle/adapter/wake.rs",src/"wake.rs")
