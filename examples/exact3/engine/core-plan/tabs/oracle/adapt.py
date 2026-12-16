"""Mount generated bindings only in a disposable Exact3 copy."""
from pathlib import Path
from overlay import sub, here
import shutil

def body(code, name, text, after=''):
    start = code.index('fn '+name+'(',code.index(after))
    begin = code.index('{',start)
    end = begin + 1
    depth = 1
    while depth:
        depth += (code[end]=='{') - (code[end]=='}')
        end+=1
    return code[:begin+1]+'\n'+text+'\n'+code[end-1:]

def install(code, upstream, src):
    script = (upstream.parent/'build.rs').read_text()
    script = sub(script,'fn main() {','''fn main() {
    let dir=std::env::var("CP_TABS_ABI").unwrap();
    println!("cargo:rustc-link-search=native={dir}");
    println!("cargo:rustc-link-lib=static=tabs");
    for file in ["libtabs.a","tabs.rs"] {
        println!("cargo:rerun-if-changed={dir}/{file}");
    }
    std::fs::copy(std::path::Path::new(&dir).join("tabs.rs"),
        std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("tabs_abi.rs")).unwrap();
''')
    (src.parent/'build.rs').write_text(script)
    code+='\n#[allow(dead_code,unused_imports)]\nmod abi { include!(concat!(env!("OUT_DIR"),"/tabs_abi.rs")); }\n'
    # Remove both private search helpers and the original selector.
    a=code.index("    /// The navigation root a panel")
    b=code.index("/// The boot passes",a)
    return code[:a]+(here/'adapter/open.rs').read_text()+code[b:]
