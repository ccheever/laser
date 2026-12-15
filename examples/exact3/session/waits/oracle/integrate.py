import os,shutil,re,subprocess
from pathlib import Path
from check import d,env,run

def install():
    w=d/'workspace'
    if not w.exists():
        shutil.copytree(env['RUST_TREE'],w,symlinks=True,ignore=shutil.ignore_patterns('target','.git'))
    src=w/'session/src'
    for f in Path('oracle/adapter').glob('*.rs'):
        shutil.copyfile(f,src/f.name)
    s=Path(env['RUST_TREE'],'session/src/lib.rs').read_text()
    (src/'lib.rs').write_text(s+'\nmod wait_wire;\n')
    obs=w/'plan/observe'
    for f in Path('vendor/observe/oracle/adapter').glob('*.rs'):
        shutil.copyfile(f,obs/'src'/f.name)
    lib=obs/'src/lib.rs'
    lib.write_text(lib.read_text().replace('mod k {','pub mod k {'))
    shutil.copyfile(d/'waits.rs',obs/'src/bindings.rs')
    (obs/'build.rs').write_text('fn main(){println!("cargo:rustc-link-search=native='+str(d)+'");println!("cargo:rustc-link-lib=static=waits");println!("cargo:rerun-if-changed='+str(d)+'/libwaits.a");}\n')
    import evaluator, plan_image
    plan_image.install(w)
    evaluator.install_eval(w)
    with (src/'lib.rs').open('a') as f: print('mod wait_eval;',file=f)
    for name in ['ce','redirect','image']:
        shutil.copyfile(d/(name+'.rs'),obs/'src'/(name+'.rs'))
        with lib.open('a') as f: print('pub mod '+name+';',file=f)
    build=obs/'build.rs'
    build.write_text(build.read_text().replace('fn main(){','fn main(){println!("cargo:rustc-link-lib=static=image");println!("cargo:rustc-link-lib=static=ce");println!("cargo:rustc-link-lib=static=redirect");'))
    isolate(w)
    return w

def isolate(w):
    # The test sources remain byte identical. Change the temp root for
    # their hard-coded fixture names in the enclosing harness only.
    test=Path('oracle/temp.rs').read_text()
    lib=w/'session/src/lib.rs'
    lib.write_text(lib.read_text().replace('macro_rules! pick',test+'\nmacro_rules! pick'))
    support=w/'session/tests/support'
    shutil.copyfile(Path(env['RUST_TREE'])/'session/tests/support/mod.rs',support/'original.rs')
    (support/'mod.rs').write_text(test+'\n#[path="original.rs"] mod original;\npub use original::*;\n')
    (w/'session/leases_tmp.rs').write_text(test+'\n#[path="tests/leases.rs"] mod leases;\n')
    manifest=w/'session/Cargo.toml'
    manifest.write_text((Path(env['RUST_TREE'])/'session/Cargo.toml').read_text()+'\n[[test]]\nname="leases"\npath="leases_tmp.rs"\n')


def browser(w):
    # Reuse an existing checkout dependency or Bun's read-only package
    # cache. No install or download. Missing browser tests still run.
    import json
    version=json.loads((w/'package.json').read_text())['devDependencies']['playwright-core']
    local=w/'node_modules/playwright-core'
    if local.is_dir():return ('cached ' if local.is_symlink() else 'workspace ')+version
    cached=Path.home()/'.bun/install/cache'/('playwright-core@'+version+'@@@1')
    if (cached/'package.json').is_file() and json.loads((cached/'package.json').read_text())['version']==version:
        local.parent.mkdir(exist_ok=True)
        local.symlink_to(cached,target_is_directory=True)
        return 'cached '+version
    return 'unavailable'
