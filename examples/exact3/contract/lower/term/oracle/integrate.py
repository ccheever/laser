"""Install the generated ABI and projection in an isolated copy of Exact3."""
import os, shutil, re, sys, subprocess
from pathlib import Path
oracle=Path(__file__).resolve().parent
def prepare(tree,work):
    repo=work/'integrated'
    if repo.exists():shutil.rmtree(repo)
    if sys.platform=='darwin':
        subprocess.run(['cp','-cR',tree,repo],check=True)
    else:
        shutil.copytree(tree,repo,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    crate=repo/'contract/lower'
    src=crate/'src'
    # Keep original public declarations and every test. No reference function
    # from the termination module is left in the scratch crate.
    rust=(src/'termination.rs').read_text()
    public=rust[rust.index('pub const LIST_STEP_LIMIT'):rust.index('impl SiteBound')].replace(': Remedies,',': u8,')
    bridge=(oracle/'adapter/bridge.rs').read_text().replace('// PUBLIC_DATA',public)
    harness=(oracle/'plans.rs').read_text()
    bridge+='\n#[cfg(test)]\n'+harness[harness.index('fn input('):harness.index('fn words(')]
    (src/'termination.rs').write_text(bridge)
    sub=src/'termination'
    (sub/'coverage').mkdir()
    for f in sub.glob('*.rs'):
        if not f.name.endswith('tests.rs'):f.unlink()
    projection=(oracle/'adapter/plan.rs').read_text().split('#[cfg(oracle)]')[0]
    (sub/'projection.rs').write_text(projection)
    abi=crate/'term_abi'
    abi.mkdir()
    (abi/'Cargo.toml').write_text('[package]\nname="term-abi"\nversion="0.1.0"\nedition="2024"\n[lib]\npath="lib.rs"\n')
    (abi/'build.rs').write_text('fn main(){println!("cargo:rustc-link-search=native={}",env!("CARGO_MANIFEST_DIR"));println!("cargo:rustc-link-lib=static=term");}\n')
    shutil.copyfile(work/'abi/term.rs',abi/'lib.rs')
    shutil.copyfile(work/'libterm.a',abi/'libterm.a')
    file=crate/'Cargo.toml'
    file.write_text(file.read_text().replace('[dependencies]','[dependencies]\nterm-abi={path="term_abi"}'))
    lock=repo/'Cargo.lock'
    body=lock.read_text()
    at=body.index(']',body.index('dependencies = [',body.index('name = "contract-lower"')))
    lock.write_text(body[:at]+' "term-abi",\n'+body[at:]+'\n[[package]]\nname = "term-abi"\nversion = "0.1.0"\n')
    for f in [sub/'tests.rs',sub/'coverage_tests.rs',*crate.glob('tests/**/*.rs')]:
        assert f.read_bytes()==(tree/f.relative_to(repo)).read_bytes()
    return repo
if __name__=='__main__':
    prepare(Path(os.environ['RUST_TREE']),Path(sys.argv[1]))
