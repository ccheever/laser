"""Retain the public type declarations and constructor forwarding shims."""
from pathlib import Path
import shutil


def install(tree, work, rust):
    dst = tree/'engine/worker'
    original = (rust/'engine/worker/src/lib.rs').read_text().splitlines(True)
    def part(a,b):
        return ''.join(original[a-1:b])
    root=Path('oracle/adapter')
    source=((part(1,34) + part(46,61) + part(63,71)).replace('forbid(unsafe_code)','deny(unsafe_code)') +
            part(140,155) + (root/'host.rs').read_text() + part(222,302) +
            (root/'worker.rs').read_text())
    (dst/'src/lib.rs').write_text(source)
    shutil.copy2(work/'abi/worker.rs',dst/'src/k.rs')
    (dst/'build.rs').write_text('''fn main() {
    println!("cargo:rerun-if-env-changed=EW_LIB");
    let path=std::env::var("EW_LIB").unwrap();
    println!("cargo:rustc-link-search=native={path}");
    println!("cargo:rustc-link-lib=static=worker");
    println!("cargo:rerun-if-changed={path}/libworker.a");
}
''')


def restore(tree, rust):
    dst=tree/'engine/worker'
    for name in ('build.rs','src/k.rs'):
        (dst/name).unlink(missing_ok=True)
    shutil.copyfile(rust/'engine/worker/src/lib.rs',dst/'src/lib.rs')
