from pathlib import Path
import os, shutil

root=Path(__file__).resolve().parent
target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
work=target/'ps_audit'
game=work/'game'
crate=game/'physics/sources'
log=work/'traces'
def overlay():
    tree=Path(os.environ['RUST_TREE']).resolve()
    work.mkdir(parents=True,exist_ok=True)
    for name in ('gpu','apple','android','rust-toolchain.toml','package.json'):
        p=work/name
        if not p.exists() and (tree/name).exists(): p.symlink_to(tree/name)
    if game.exists(): shutil.rmtree(game)
    shutil.copytree(tree/'game',game,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    (crate/'src/lib.rs').touch()
def replace(name,old,new):
    p=crate/'src'/name
    src=p.read_text()
    assert old in src, (name,old)
    p.write_text(src.replace(old,new))
def capture():
    import filecmp
    # Preserve mtimes only for byte-identical inputs. Cargo can reuse the
    # original dependent builds while all fixtures run again.
    old=work/'previous'
    if old.exists(): shutil.rmtree(old)
    if game.exists(): game.rename(old)
    overlay()
    if log.exists(): shutil.rmtree(log)
    log.mkdir()
    for tier in ['2d','3d']:
        src=game/'physics'/tier/'src'
        for f in ['wire.rs','harvest.rs']: shutil.copyfile(root/f,src/f)
        with (src/'lib.rs').open('a') as f: f.write('\nmod harvest;\n')
    for name in ['candidates.rs','contact_world.rs']:
        replace(name,'windows, Attempt','Attempt')
        replace(name,'windows(', 'crate::harvest::windows(')
    for name in ['candidates.rs','prescribed.rs']:
        replace(name,'exact_game_physics_sources::union(', 'crate::harvest::union(')
    replace('prescribed.rs','windows(', 'crate::harvest::windows(')
    replace('candidates.rs','exact_game_physics_sources::at_end(', 'crate::harvest::at_end(')
    for path in game.rglob('*.rs'):
        prior=old/path.relative_to(game)
        if prior.exists() and filecmp.cmp(path,prior,shallow=False):
            shutil.copystat(prior,path)
    if old.exists(): shutil.rmtree(old)
if __name__=='__main__': capture()

def adapter():
    overlay()
    src=crate/'src'
    shutil.copyfile(work/'abi/ps.rs',src/'k.rs')
    (crate/'build.rs').write_text('fn main(){ println!("cargo:rustc-link-search=native={}",std::env::var("PS_LIB").unwrap()); println!("cargo:rustc-link-lib=static=ps"); }\n')
    os.environ['PS_LIB']=str(work)
    replace('lib.rs','#![forbid(unsafe_code)]','#![deny(unsafe_code)]\n#[allow(unsafe_code, dead_code)] pub mod k;')
    wire=(root/'wire.rs').read_text().split('fn vector',1)[1]
    (src/'windows.rs').write_text((root/'adapter/windows.rs').read_text()+'\nfn vector'+wire)
