from pathlib import Path
import os, re, shutil

def replace_between(src,begin,end,body):
    a=src.index(begin)
    b=src.index(end,a+len(begin))
    return src[:a]+body+"\n\n"+src[b:]

def install(crate,tmp):
    src=crate/"src"
    lib=src/"lib.rs"
    lib.write_text(lib.read_text()+'\n#[allow(unused_imports)]\nmod tui_abi { include!(env!("TUI_ABI")); }\n')
    os.environ["TUI_ABI"] = str(tmp/"tui.rs")
    (crate/"build.rs").write_text("""
fn main() {
    let path=std::env::var("TUI_ABI").unwrap();
    let dir=std::path::Path::new(&path).parent().unwrap();
    println!("cargo:rustc-link-search=native={}",dir.display());
    println!("cargo:rustc-link-lib=static=tui");
    println!("cargo:rerun-if-changed={}/libtui.a",dir.display());
}
""")
    reload=src/"reload.rs"
    code=reload.read_text()
    code=code.replace("use std::collections::VecDeque;", "use crate::tui_abi::ffi;")
    code=replace_between(code,'#[cfg(feature = "dev-reload")]\npub struct GenerationRing',
                         '/// Portable non-blocking',Path("oracle/adapter/ring.rs").read_text())
    reload.write_text(code)
    shutil.copyfile("oracle/adapter/wake.rs",src/"wake.rs")

def count(output):
    totals = re.findall(r"test result: ok\. (\d+) passed",output)
    assert totals and sum(map(int,totals))
    return sum(map(int,totals))
