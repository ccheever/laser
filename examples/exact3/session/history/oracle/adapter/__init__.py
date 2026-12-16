"""Install generated FFI and the narrow overlay in an isolated Cargo workspace."""
from pathlib import Path
import hashlib
import shutil


def install(tree, dest):
    session=tree/"session"
    bindings=session/"ses_bindings"
    bindings.mkdir()
    (bindings/"Cargo.toml").write_text("""[package]
name = "ses_bindings"
version = "0.1.0"
edition = "2021"
[lib]
path = "lib.rs"
""")
    shutil.copyfile(dest/"session.rs",bindings/"lib.rs")
    # Several disposable workspaces share a Cargo target. A cached build
    # script must never point into a previous workspace or link its K.
    archive=dest/"libsession.a"
    name="session_"+hashlib.sha256(archive.read_bytes()).hexdigest()
    shutil.copyfile(archive,bindings/("lib"+name+".a"))
    (bindings/"build.rs").write_text('''fn main() {
    println!("cargo:rustc-link-search=native={}",std::env::var("CARGO_MANIFEST_DIR").unwrap());
    println!("cargo:rustc-link-lib=static=ARCHIVE");
    println!("cargo:rerun-if-changed=libARCHIVE.a");
}
'''.replace("ARCHIVE",name))
    manifest=session/"Cargo.toml"
    manifest.write_text(manifest.read_text().replace("[dependencies]\n",
        '[dependencies]\nses_bindings = {path = "ses_bindings"}\n',1))
    lock=tree/"Cargo.lock"
    body=lock.read_text()
    i=body.index("dependencies = [",body.index('name = "exact-session"'))+len('dependencies = [')
    lock.write_text(body[:i]+'\n "ses_bindings",'+body[i:]+
        '\n[[package]]\nname = "ses_bindings"\nversion = "0.1.0"\n')
    # A hit is a completed FFI call, including calls from the built exact CLI.
    import re
    generated=bindings/"lib.rs"
    def instrument(m):
        return """
    static SKIP: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *SKIP.get_or_init(||std::env::var("HISTORY_SKIP").as_deref()==Ok("NAME")) {
        std::fs::write(std::env::var_os("HISTORY_SENTINEL").unwrap(),"NAME").unwrap();
        return Err(LaserError::ContractViolation);
    }
""".replace("NAME",m[1])+m[0]+"""
    if st == 0 {
        thread_local! { static HIT: std::sync::Once = std::sync::Once::new(); }
        HIT.with(|hit| hit.call_once(|| {
            if let Some(dir)=std::env::var_os("HISTORY_HITS") {
                let dir=std::path::Path::new(&dir).join("NAME");
                std::fs::create_dir_all(&dir).unwrap();
                let t=std::thread::current();
                if let Some(test)=t.name().filter(|n|n.contains("::") && n.len()<240 && !n.contains('/')) {
                    std::fs::write(dir.join(test),"").unwrap();
                }
            }
        }));
    }""".replace("NAME",m[1])
    code,count=re.subn(r"(?m)^    let st = unsafe \{ laser_(ses_\w+)\(.*$",instrument,generated.read_text())
    assert count
    generated.write_text(code)
    src=session/"src"
    b=src/"state/between.rs"
    b.write_text(b.read_text().split("impl Between {")[0]+Path("oracle/adapter/between.rs").read_text())
    for name in ["state/layout","state/replies","record"]:
        replacement=Path("oracle/adapter")/(Path(name).name+".rs")
        if replacement.exists():
            shutil.copyfile(replacement,src/(name+".rs"))
