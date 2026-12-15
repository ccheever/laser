"""Write the reference workspace: the two unmodified crates and two harness packages.

Cargo resolves every library the harnesses link, so no script names a
directory inside the target directory.
"""
import os
import re
import sys
from pathlib import Path

rust = Path(sys.argv[1])
manifest = (rust / "Cargo.toml").read_text()


def section(name):
    found = re.search(r"^\[" + re.escape(name) + r"\]\n(?:(?!\[|\n).*\n)*", manifest, re.M)
    assert found, name
    return found[0]


Path("Cargo.toml").write_text(
    '[workspace]\nmembers = ["trust", "data/crypto", "harvest", "kcheck"]\nresolver = "2"\n\n'
    + section("workspace.package") + "\n" + section("profile.release"))
Path("Cargo.lock").write_text((rust / "Cargo.lock").read_text())

DEPS = """
[dependencies]
exact-trust = { path = "../trust" }
exact-data-crypto = { path = "../data/crypto" }
ring = "0.17"
"""
# Both crates' checks may share a target directory, so each names its own
# executables.
crate = os.environ["CHECK_CRATE"]
for name, build in (("harvest", ""), ("kcheck", 'build = "build.rs"\n')):
    Path(name).mkdir(exist_ok=True)
    Path(name, "Cargo.toml").write_text(
        f'[package]\nname = "exact3-k-{name}"\nversion = "0.0.0"\nedition = "2021"\npublish = false\n{build}'
        f'{DEPS}\n[[bin]]\nname = "{crate}-{name}"\npath = "main.rs"\n')
    Path(name, "main.rs").write_text("fn main() {}\n")
Path("kcheck", "build.rs").write_text("""// Links the K static library named by the stage that builds this package.
fn main() {
    let dir = std::env::var("K_LIB_DIR").expect("K_LIB_DIR");
    let name = std::env::var("K_LIB_NAME").expect("K_LIB_NAME");
    println!("cargo:rustc-link-search=native={dir}");
    println!("cargo:rustc-link-lib=static={name}");
    println!("cargo:rerun-if-env-changed=K_LIB_DIR");
    println!("cargo:rerun-if-env-changed=K_LIB_NAME");
    println!("cargo:rerun-if-changed={dir}/lib{name}.a");
}
""")
