"""Only edit an isolated copy. Tests and dependent sources are copied byte for byte."""
import shutil, os, subprocess, sys
from pathlib import Path

here=Path(__file__).resolve().parent
work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'ast_work'
dest=work/'overlay'
src=Path(os.environ['RUST_TREE']).resolve()
if dest.exists():
    shutil.rmtree(dest)
shutil.copytree(src,dest,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
stamp=dest/'apple/stamp'
# Keep the generated unsafe bindings outside the forbid(unsafe_code) crate.
bindings=dest/'apple/stamp-abi'
bindings.mkdir()
(bindings/'Cargo.toml').write_text('''[package]
name = "ast"
version = "0.1.0"
edition = "2021"
[lib]
path = "ast.rs"
''')
shutil.copyfile(work/'ast.rs',bindings/'ast.rs')
(bindings/'build.rs').write_text('''fn main() {
    println!("cargo:rustc-link-search=native={}", std::env::var("AST_LINK").unwrap());
    println!("cargo:rustc-link-lib=static=ast");
}
''')
p=stamp/'Cargo.toml'
p.write_text(p.read_text()+'\n[dependencies.ast]\npath = "../stamp-abi"\n')
p=dest/'Cargo.lock'
lock=p.read_text()
i=lock.index('dependencies = [',lock.index('name = "exact-apple-stamp"'))+len('dependencies = [')
p.write_text(lock[:i]+'\n "ast",'+lock[i:]+'\n[[package]]\nname = "ast"\nversion = "0.1.0"\n')
p=stamp/'src/lib.rs'
p.write_text(p.read_text()+'\nextern crate ast;\n')
p=stamp/'src/manifest_impact.rs'
prefix=p.read_text().split('include!')[0]
subprocess.run(['rustc','--edition=2021',here/'constants.rs','--extern',f'ast={work}/libast.rlib','-o',work/'constants'],check=True)
constants=subprocess.check_output([work/'constants'],text=True)
p.write_text(prefix+constants+(here/p.name).read_text())
(stamp/'build.rs').unlink()
