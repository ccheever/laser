"""Link only the generated K library, in a private copy of the Cargo workspace."""
from pathlib import Path
import hashlib
import re
import shutil


def bindings(tree, dest):
    package = tree/"session/resident_k"
    package.mkdir()
    (package/"Cargo.toml").write_text("""[package]
name = "resident_k"
version = "0.1.0"
edition = "2021"
[lib]
path = "lib.rs"
""")
    archive = dest/"libresident.a"
    name = "resident_" + hashlib.sha256(archive.read_bytes()).hexdigest()
    shutil.copyfile(archive, package/("lib"+name+".a"))
    shutil.copyfile(dest/"resident.rs", package/"lib.rs")
    (package/"build.rs").write_text('''fn main() {
    println!("cargo:rustc-link-search=native={}", std::env::var("CARGO_MANIFEST_DIR").unwrap());
    println!("cargo:rustc-link-lib=static=ARCHIVE");
    println!("cargo:rerun-if-changed=libARCHIVE.a");
}
'''.replace("ARCHIVE", name))
    manifest = tree/"session/Cargo.toml"
    manifest.write_text(manifest.read_text().replace("[dependencies]\n",
        '[dependencies]\nresident_k = {path = "resident_k"}\n', 1))
    lock = tree/"Cargo.lock"
    s = lock.read_text()
    at = s.index("dependencies = [", s.index('name = "exact-session"')) + len("dependencies = [")
    lock.write_text(s[:at]+'\n "resident_k",'+s[at:]+
                    '\n[[package]]\nname = "resident_k"\nversion = "0.1.0"\n')


def replace(s, old, new):
    assert s.count(old) == 1, old
    return s.replace(old, new)


def overlay(s):
    start = s.index("        let site = u32::try_from(site)")
    end = s.index("\n    }", start)
    s = s[:start] + '''        let row = resident_k::ses_resident_mount(site, use_id.is_some(), use_id.unwrap_or(0), 1).unwrap();
        assert_ne!(row.keys, 0, "a mounted node must fit the plan");
        Self { address: row.address, keys }''' + s[end:]
    s = replace(s, "site: self.address >> 32,", "site: resident_k::ses_resident_site(self.address).unwrap(),")
    s = replace(s, "(self.address as u32).checked_sub(1)",
                "u32::try_from(resident_k::ses_resident_use(self.address).unwrap()).ok()")
    s = replace(s, "crate::digest(prefix, input.as_bytes())",
                "resident_k::ses_resident_digest(prefix, input.as_bytes()).unwrap()")
    return s


def install(tree, dest):
    bindings(tree, dest)
    module = tree/"session/src/state.rs"
    src = overlay(module.read_text())
    module.write_text(src)
    return sorted(set(re.findall(r"resident_k::(ses_\w+)", src)))
