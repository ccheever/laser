from pathlib import Path
import os, shutil, filecmp

root=Path(__file__).resolve().parent
base=Path(os.environ['CARGO_TARGET_DIR']).resolve()
target=base/'target'
os.environ['CARGO_TARGET_DIR']=str(target)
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
def fresh():
    # Preserve mtimes only for byte-identical inputs. Cargo can reuse the
    # original dependent builds while all fixtures run again.
    old=work/'previous'
    if old.exists(): shutil.rmtree(old)
    if game.exists(): game.rename(old)
    overlay()
    return old

def reuse(old):
    for path in game.rglob('*.rs'):
        prior=old/path.relative_to(game)
        if prior.exists() and filecmp.cmp(path,prior,shallow=False):
            shutil.copystat(prior,path)
    if old.exists(): shutil.rmtree(old)

def capture():
    old=fresh()
    if log.exists(): shutil.rmtree(log)
    log.mkdir()
    os.environ['PS_DEFAULTS']=str(work)
    with (crate/'src/tier.rs').open('a') as f: f.write((root/'defaults.rs').read_text())
    for tier in ['2d','3d']:
        src=game/'physics'/tier/'src'
        for f in ['wire.rs','harvest.rs','edges.rs']: shutil.copyfile(root/f,src/f)
        with (src/'lib.rs').open('a') as f: f.write('\nmod harvest;\n')
    for name in ['candidates.rs','contact_world.rs']:
        replace(name,'windows, Attempt','Attempt')
        replace(name,'windows(', 'crate::harvest::windows(')
    for name in ['candidates.rs','prescribed.rs']:
        replace(name,'exact_game_physics_sources::union(', 'crate::harvest::union(')
    replace('prescribed.rs','windows(', 'crate::harvest::windows(')
    replace('candidates.rs','exact_game_physics_sources::at_end(', 'crate::harvest::at_end(')
    reuse(old)

def adapter():
    global work, game, crate
    library=work
    work=base/'integrate'/'ps_audit'
    game=work/'game'
    crate=game/'physics/sources'
    os.environ['CARGO_TARGET_DIR']=str(work.parent)
    old=fresh()
    archive=work/'libps.a'
    changed=not archive.exists() or not filecmp.cmp(library/'libps.a',archive,shallow=False)
    if changed: shutil.copyfile(library/'libps.a',archive)
    src=crate/'src'
    shutil.copyfile(library/'abi/ps.rs',src/'k.rs')
    from skip import instrument
    instrument(src/"k.rs")
    (crate/'build.rs').write_text('fn main(){ println!("cargo:rustc-link-search=native={}",std::env::var("PS_LIB").unwrap()); println!("cargo:rustc-link-lib=static=ps"); }\n')
    os.environ['PS_LIB']=str(work)
    replace('lib.rs','#![forbid(unsafe_code)]','#![deny(unsafe_code)]\n#[allow(unsafe_code, dead_code)] pub mod k;')
    wire=(root/'wire.rs').read_text().split('fn vector',1)[1]
    (src/'windows.rs').write_text((root/'adapter/windows.rs').read_text()+'\nfn vector'+wire)
    shutil.copyfile(root/'adapter/slots.rs',src/'slots.rs')
    scratch()
    import transaction
    transaction.install()
    import selection
    selection.install()
    import terrain
    terrain.install()
    reuse(old)
    if changed: (crate/'build.rs').touch()

def private():
    src=crate/'src'
    shutil.copyfile(root/'private.rs',src/'private.rs')
    with (src/'slots.rs').open('a') as f: f.write('\n#[cfg(test)] #[path="private.rs"] mod port_vectors;\n')
    os.environ['PS_PRIVATE']=str(work/'private.lsrk')

def body(file, signature, code):
    path=crate/'src'/file
    src=path.read_text()
    pos=src.index('{',src.index(signature))
    depth=1
    end=pos+1
    while depth:
        depth+=(src[end]=='{')-(src[end]=='}')
        end+=1
    path.write_text(src[:pos+1]+'\n'+code+'\n'+src[end-1:])

def scratch():
    body('selection.rs','pub fn add(','''        let mut b=[self.used,0];
        let limit=self.limits.max_scratch_bytes;
        match k::ps_scratch(limit,count,stride,&mut b).unwrap() {
            0=>{self.used=b[0];Ok(())},
            1=>Err(StepError::Overflow("scratch bytes")),
            _=>Err(StepError::Capacity{field:"max_scratch_bytes",required:b[1],limit:limit.into()}),
        }''')

def geometry():
    src=crate/'src'
    shutil.copyfile(root/'geometry.rs',src/'geometry.rs')
    with (src/'selection.rs').open('a') as f: f.write('\n#[cfg(test)] #[path="geometry.rs"] mod port_geometry;\n')
    os.environ['PS_GEOM']=str(work/'geometry.lsrk')
    (src/'wire.rs').write_text((root/'wire.rs').read_text().replace('exact_game_physics_sources::rigid','crate::rigid'))
    os.environ['PS_SAVED']=str(work/'saved.lsrk')

def attempt():
    dest=game/'physics/3d/examples'
    dest.mkdir(exist_ok=True)
    shutil.copyfile(root/'attempt.rs',dest/'attempt.rs')
    os.environ['PS_ATTEMPT']=str(work/'attempt.lsrk')

def routes():
    src=crate/'src'
    shutil.copyfile(root/'routes.rs',src/'routes.rs')
    with (src/'lib.rs').open('a') as f: f.write('\n#[cfg(test)] mod routes;\n')
    os.environ['PS_ROUTES']=str(work/'routes.lsrk')
