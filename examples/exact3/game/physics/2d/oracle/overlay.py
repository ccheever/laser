"""Build isolated sibling crates without writing into the reference."""
from pathlib import Path
import os,shutil
s=Path(os.environ['S'])
game=Path(os.environ['RUST_TREE'])/'game'

def copy_source(name):
    ws=s/name
    base=ws/'physics/2d'
    if base.exists():shutil.rmtree(base)
    shutil.copytree(game/'physics/2d',base)
    for dep in ('core','sources','scripts'):
        dst=base.parent/dep
        if not dst.exists():dst.symlink_to(game/'physics'/dep,target_is_directory=True)
    return base/'src'

def add(path,text):
    with path.open('a') as f:f.write('\n'+text+'\n')

def trace_workspace():
    # Cargo resolves the dependency graph in a fresh test workspace.
    # Only physics/2d is rewritten. Its siblings are read-only inputs.
    ws=s/'instrumented'
    local=ws/'game'
    for path,child in [(game,'physics'),(game/'physics','2d')]:
        copy=local/path.relative_to(game)
        copy.mkdir(parents=True,exist_ok=True)
        for part in path.iterdir():
            if part.name==child or part.name=='target':continue
            dst=copy/part.name
            if not dst.is_symlink():dst.symlink_to(part,target_is_directory=part.is_dir())
    for part in ('gpu','android','apple'):
        dst=ws/part
        if not dst.is_symlink():dst.symlink_to(game.parent/part,target_is_directory=True)
    shutil.copytree(game/'physics/2d',local/'physics/2d',dirs_exist_ok=True)
    return ws

def workspace():
    ws=s/'integrated'
    if not (ws/'game').exists():
        shutil.copytree(game,ws/'game',symlinks=True)
        for part in ('gpu','android','apple'):
            (ws/part).symlink_to(game.parent/part,target_is_directory=True)
    base=ws/'game/physics/2d'
    for name in ['physics/2d','fixtures/wharf']:
        shutil.copytree(game/name,ws/'game'/name,dirs_exist_ok=True)
    return ws

def integration(run,latest=False):
    from adapter import adapt
    from results import counts,failures
    import json,hashlib
    ws=workspace()
    base=ws/'game/physics/2d'
    if latest:
        from contact_tests import install
        install(base/'src',True,True)
        from installed import verify
        verify(base/'src')
    else:adapt(base/'src')
    for name in ['physics/2d','fixtures/wharf']:
        for p in (game/name/'tests').rglob('*'):
            if p.is_file():assert p.read_bytes()==(ws/'game'/p.relative_to(game)).read_bytes()
    env=dict(os.environ,CARGO_TARGET_DIR=str(s/'integrated-target'),CARGO_PROFILE_TEST_DEBUG='0')
    env['RUSTFLAGS']=env['RUSTDOCFLAGS']=f'-Ldependency={s} --extern p2_bridge={s}/libp2_bridge.rlib'
    results={}
    for crate in ('physics-2d','wharf'):
        output=run('cargo','test','--offline','--locked','--no-fail-fast','-p','exact-game-'+crate,
                   '--','--test-threads=2',cwd=ws/'game',env=env,negative=True)
        (s/(crate+'.log')).write_text(output)
        results[crate]=counts(output)
        (s/(crate+'.failures')).write_text(failures(output))
        (s/'integrated.json').write_text(json.dumps(results,indent=2))
        print(crate,results[crate],flush=True)
    results["adapter_sha256"]=hashlib.sha256(b''.join(p.read_bytes() for p in sorted((base/'src').rglob('*.rs')))).hexdigest()
    (s/'integrated.json').write_text(json.dumps(results,indent=2))
    return results
