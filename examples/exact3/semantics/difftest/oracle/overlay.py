"""Only the private scratch workspace receives bindings and test instrumentation."""
from pathlib import Path
import os, re, json
import shutil
import subprocess as sp
from assemble import assemble

base = Path(os.environ['CARGO_TARGET_DIR'])/'dt'
tree = Path(os.environ['RUST_TREE']).resolve()
work = base/'work'
crate = work/'semantics/difftest'
src = crate/'src'
original = tree/'semantics/difftest/src'

def prepare():
    # Keep compiled workspace dependencies warm while restoring all source.
    def changed(source, dest):
        if not Path(dest).exists() or not Path(source).is_file() or Path(source).read_bytes()!=Path(dest).read_bytes():
            shutil.copy2(source,dest)
    shutil.copytree(tree,work,dirs_exist_ok=True,symlinks=True,copy_function=changed,
                    ignore=shutil.ignore_patterns('target','.git','.lake','node_modules'))
    for package in ('location','motion'):
        shutil.copytree(tree/'semantics/fixtures'/package,work/'semantics/node_modules/@fixture'/package,
                        dirs_exist_ok=True,copy_function=changed)

def install(build, adapter):
    files = ['state_path','rng','census','mirror']
    lib = (original/'lib.rs').read_text()
    lib += '''
mod dt_bindings { include!("dt.rs"); }
use dt_bindings::ffi as dt_ffi;
mod dt_columns;
'''
    shutil.copyfile(build/'abi/dt.rs',src/'dt.rs')
    shutil.copyfile('oracle/adapter/columns.rs',src/'dt_columns.rs')
    (crate/'build.rs').write_text('''fn main() {
    println!("cargo:rerun-if-env-changed=DT_OUTPUT");
    println!("cargo:rustc-link-search=native={}",std::env::var("DT_OUTPUT").unwrap());
    println!("cargo:rustc-link-lib=static=dt");
}
''')
    for unit in files:
        body = (original/(unit+'.rs')).read_text()
        if adapter:
            before,marker,tests = body.partition('#[cfg(test)]\nmod tests')
            body = Path('oracle/adapter',unit+'.rs').read_text()+marker+tests
        elif unit=='state_path':
            body += '\n#[cfg(test)]\npub(crate) mod dt_path_ref { include!("dt_path_ref.rs"); }\n'
            shutil.copyfile('oracle/path.rs',src/'dt_path_ref.rs')
        (src/(unit+'.rs')).write_text(body)
    if adapter:
        a = lib.index('pub fn refusal_class')
        b = lib.index('/// The unwrapped variant',a)
        lib=lib[:a]+'''pub fn refusal_class(reason: &str) -> &'static str {
    census::CLASSES[dt_ffi::dt_refusal_class(reason.as_bytes()).unwrap() as usize]
}

'''+lib[b:]
    if not adapter:
        shutil.copyfile('oracle/mirror.rs',src/'dt_mirror_ref.rs')
        shutil.copyfile('oracle/adapter/mirror.rs',src/'dt_mirror_adapter.rs')
        lib+='\n#[cfg(test)] mod dt_mirror_ref;\n#[cfg(test)] mod dt_mirror_adapter;\n'
        shutil.copyfile('oracle/census.rs',src/'dt_census_ref.rs')
        cases=(original/'census.rs').read_text().split('mod tests {')[1].split('fn a_type_refusal')[0]
        reasons=[json.loads(s) for s in re.findall(r'"(?:[^"\\]|\\.)*"',cases)]
        (src/'dt_reasons.txt').write_text('\n'.join(reasons))
        lib+='\n#[cfg(test)] mod dt_census_ref;\n'
        lib+='\n#[cfg(test)]\ninclude!("dt_harvest.rs");\n'
        shutil.copyfile('oracle/harvest.rs',src/'dt_harvest.rs')
    (src/'lib.rs').write_text(lib)
    os.environ.update(DT_OUTPUT=str(build),RUST_TEST_THREADS='2',DIFFTEST_JOBS='2',LEAN_NUM_THREADS='1')

if __name__ == '__main__':
    build = base/'trial'
    build.mkdir(exist_ok=True)
    (build/'dt.lsrk').write_text(assemble(build,['state_path','rng','census','mirror']))
    shutil.rmtree(build/'abi',ignore_errors=True)
    sp.run([os.environ['LASER'],'build',build/'dt.lsrk','--release','--lean','--emit-abi',build/'abi',
            '--static-lib',build/'libdt.a'],check=True)
    install(build,False)
    sp.run(['cargo','test','--offline','--locked','--profile','host-dev','-p','contract-difftest',
            '--lib','--','--exact','dt_harvest','--nocapture'],cwd=work,check=True)
