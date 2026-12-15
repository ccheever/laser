"""Use a disposable copy. Load checked, generated bindings as a distinct crate."""
import hashlib,os,re,shutil
from pathlib import Path
here=Path(__file__).resolve().parent

def patch(src,constants):
    bands,rest=constants.split('// quad')
    rest,metrics=rest.split('// metrics')
    (src/'metrics.rs').write_text(metrics)
    shutil.copy(here/'font.rs',src)
    quad,kinds=rest.split('// kinds')
    (src/'bands.rs').write_text(bands)
    (src/'quad.rs').write_text(quad)
    (src/'kinds.rs').write_text(kinds)
    shutil.copy(here/'encode.rs',src)
    shutil.copy(here/'sort.rs',src)

def integrate(run,work,target,tree):
    digest=hashlib.sha256((work/'libg2.a').read_bytes()).hexdigest()
    native='g2_'+digest[:16]
    deps=target/'g2-ffi'
    deps.mkdir(exist_ok=True)
    rlib=deps/f'lib{native}.rlib'
    run('rustc','--edition=2021','-O','--crate-type=rlib','--crate-name',native,
        'abi/g2.rs','-Lnative=.','-lstatic=g2','-o',rlib)
    run('rustc','--edition=2021','--extern','k='+str(rlib),here/'constants.rs','-o','constants')
    overlay=work/'overlay'
    overlay.mkdir()
    for filename in ['package.json','rust-toolchain.toml']:
        shutil.copy(tree/filename,overlay)
    for folder in ['game','gpu','apple/world','android/shell']:
        shutil.copytree(tree/folder,overlay/folder,symlinks=True,ignore=shutil.ignore_patterns('target','.git'))
    src=overlay/'game/2d/src'
    with (src/'lib.rs').open('a') as f:
        f.write(f'\nextern crate {native} as g2;\n')
    patch(src,run('./constants'))
    for crate in ['2d','tiles']:
        for path in (tree/'game'/crate/'tests').rglob('*'):
            if path.is_file(): assert path.read_bytes()==(overlay/path.relative_to(tree)).read_bytes()
    for flag in ('RUSTFLAGS','RUSTDOCFLAGS'):
        os.environ[flag]=os.environ.get(flag,'')+' -L'+str(deps)
    print("Running 2d and tiles in",overlay,flush=True)
    log=run('cargo','test','--offline','--locked','--no-fail-fast','-p','exact-game-2d','-p','exact-game-tiles',
            '--','--test-threads=2',cwd=overlay/'game')
    counts={p:dict(passed=0,ignored=0) for p in ('exact_game_2d','exact_game_tiles')}
    for line in log.splitlines():
        if 'Running unittests' in line or 'Doc-tests ' in line:
            package=next(p for p in counts if p in line)
        match=re.match(r'test result: ok. (\d+) passed; 0 failed; (\d+) ignored',line)
        if match:
            counts[package]['passed']+=int(match[1])
            counts[package]['ignored']+=int(match[2])
    assert all(c['passed'] for c in counts.values())
    print(counts)
    return dict(packages=counts,archive_sha256=digest)
