"""Only the private scratch workspace receives bindings and test instrumentation."""
from pathlib import Path
import os, re
import shutil
from bypass import copies

base = Path(os.environ['CARGO_TARGET_DIR'])/'dt'
tree = Path(os.environ.get('RUST_TREE', '.')).resolve()
work = base/'work'
crate = work/'semantics/difftest'
src = crate/'dt_impl'
original = tree/'semantics/difftest/src'

def prepare():
    # Keep compiled workspace dependencies warm while restoring all source.
    def changed(source, dest):
        if not Path(dest).exists() or not Path(source).is_file() or Path(source).read_bytes()!=Path(dest).read_bytes():
            shutil.copy2(source,dest)
    def skip(parent, names):
        ignored = {'.git','.lake','node_modules'}
        if Path(parent) == tree:
            ignored.add('target')
        for name in names:
            source = Path(parent)/name
            dest = work/source.relative_to(tree)
            if source.is_symlink() and dest.is_symlink() and source.readlink()==dest.readlink():
                ignored.add(name)
        return ignored
    assert (original/'rng.rs').is_file() and not work.resolve().is_relative_to(tree)
    shutil.copytree(tree,work,dirs_exist_ok=True,symlinks=True,copy_function=changed,ignore=skip)
    for package in ('location','motion'):
        shutil.copytree(tree/'semantics/fixtures'/package,work/'semantics/node_modules/@fixture'/package,
                        dirs_exist_ok=True,copy_function=changed)

def case_module(unit, name):
    tests=(original/(unit+'.rs')).read_text().split('mod tests {',1)[1].rsplit('}',1)[0]
    calls=re.findall(r'#\[test\]\s+fn (\w+)\(\)',tests)
    assert len(calls)==tests.count('#[test]') and calls
    run=''.join(fn+'();' for fn in calls)
    return 'mod '+name+' {'+tests+'\npub(super) fn capture(){'+run+'}\n}\n'

def install(build, adapter):
    # gate::inputs fingerprints the entire real src tree. Compile a sibling
    # library so the test reads the exact source whose recording it checks.
    if src.exists():
        shutil.rmtree(src)
    shutil.copytree(original,src)
    manifest=(original.parent/'Cargo.toml').read_text()
    assert manifest.count('[lib]')==1
    (crate/'Cargo.toml').write_text(manifest.replace('[lib]', '[lib]\npath = "dt_impl/lib.rs"'))
    files = ['state_path','rng','census','mirror','shrink']
    lib = (original/'lib.rs').read_text()
    lib += '''
#[allow(unused_imports)]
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
            module=Path('compare/oracle/adapter.rs') if unit=='shrink' else Path('oracle/adapter',unit+'.rs')
            body = module.read_text()+marker+tests
        elif unit=='state_path':
            body += '\n#[cfg(test)]\npub(crate) mod dt_path_ref { include!("dt_path_ref.rs"); }\n'
            (src/'dt_path_ref.rs').write_text(Path('oracle/path.rs').read_text()+
                case_module('state_path','item_cases'))
        (src/(unit+'.rs')).write_text(body)
    shutil.copyfile('compare/oracle/directory.rs',src/'dt_directory.rs')
    lib+='\nmod dt_directory;\n'
    if adapter:
        from compare.oracle import gate_overlay
        (src/'gate.rs').write_text(gate_overlay.adapted((original/'gate.rs').read_text()))
        shutil.copyfile('compare/oracle/sidecar_adapter.rs',src/'property_corpus.rs')
        (src/'dt_ffi.rs').write_text(calls((src/'dt.rs').read_text()))
        lib=lib.replace('use dt_bindings::ffi as dt_ffi;', 'mod dt_ffi;')
        a = lib.index('/// A deterministic seed for a case name.')
        b = lib.index('/// A case run on the runner',a)
        lib=lib[:a]+lib[b:]
        a = lib.index("/// Compile a case's program")
        b = lib.index("/// Where generated modules",a)
        lib=lib[:a]+Path('compare/oracle/batch_adapter.rs').read_text()+lib[b:]
        a = lib.index("/// Run `cases` on both sides")
        b = lib.index("/// A copy of a Lean case",a)
        lib=lib[:a]+lib[b:]
        a = lib.index("/// Check expectations against either evaluator")
        b = lib.index("/// Drop chunks",a)
        lib=lib[:a]+Path('compare/oracle/corpus_adapter.rs').read_text()+lib[b:]
        a = lib.index("/// The runner's refusals for passing")
        b = lib.index("/// Check a corpus case",a)
        lib=(lib[:a]+Path('oracle/adapter/refusal.rs').read_text()+
             Path('compare/oracle/verdict.rs').read_text()+lib[b:])
    if not adapter:
        with (src/'rng.rs').open('a') as f:
            f.write('\npub(crate) fn observed_seed(r:Rng)->u64{r.0}\n')
        with (src/'state_path.rs').open('a') as f:
            f.write('\npub(crate) fn observed_item(s:&str,i:usize,a:char,b:char)->Option<&str>{item(s,i,a,b)}\n')
        (src/'dt_bypass.rs').write_text(copies((src/'dt.rs').read_text()))
        lib+='\n#[cfg(test)] mod dt_bypass;\n'
        shutil.copyfile('oracle/mirror.rs',src/'dt_mirror_ref.rs')
        shutil.copyfile('oracle/adapter/mirror.rs',src/'dt_mirror_adapter.rs')
        lib+='\n#[cfg(test)] mod dt_mirror_ref;\n#[cfg(test)] mod dt_mirror_adapter;\n'
        shutil.copyfile('oracle/census.rs',src/'dt_census_ref.rs')
        tests=(original/'refusal_tests.rs').read_text()
        first,body=tests.split('\n',1)
        assert first=='use crate::{observe, oracle::Oracle, refusal_class};'
        body=body.replace('crate::census::Census::default()', 'Census::default()')
        (src/'dt_refusals.rs').write_text(Path('oracle/refusals.rs').read_text()+body+
            case_module('census','census_cases'))
        lib+='\n#[cfg(test)] mod dt_refusals;\n'
        lib+='\n#[cfg(test)] mod dt_census_ref;\n'
        lib+='\n#[cfg(test)]\ninclude!("dt_harvest.rs");\n'
        shutil.copyfile('compare/oracle/sidecar_adapter.rs',src/'dt_companions.rs')
        lib+='\n#[cfg(test)] mod dt_companions;\n'
        lib+='\n#[cfg(test)] mod dt_programs;\n'
        (src/'dt_programs.rs').write_text('use crate::*;\nuse crate::dt_companions as property_corpus;\n'+
            Path('compare/oracle/corpus_adapter.rs').read_text())
        pack=Path('compare/oracle/verdict.rs').read_text()
        (src/'dt_harvest.rs').write_text(Path('oracle/harvest.rs').read_text()+
            pack[pack.index('fn dt_pack'):pack.index('fn strip_lifted')]+
            Path('compare/oracle/fixtures.rs').read_text())
    if adapter:
        import runpy
        from combined import groups
        for row in groups():
            script=Path(row['group'],'oracle','spec.py')
            if script.exists():
                lib=runpy.run_path(str(script))['install'](src,lib)
        # Use the owner's literal writer in every job that emits a Lean term.
        for module in ('expansion','leanrun','lowering','script'):
            target=src/(module+'.rs')
            text=target.read_text()
            assert 'contract::lean::string' in text,module
            target.write_text(text.replace('contract::lean::string','crate::dt_lean_string::string'))
    shutil.copyfile('oracle/adapter/lean_string.rs',src/'dt_lean_string.rs')
    lib+='\nmod dt_lean_string;\n'
    (src/'lib.rs').write_text(lib)
    os.environ.update(DT_OUTPUT=str(build),RUST_TEST_THREADS='2',DIFFTEST_JOBS='2',LEAN_NUM_THREADS='1')

def stock():
    # The source subtree always stays identical to the pin. Restore the
    # manifest and drop only this runner's generated build directive.
    shutil.copyfile(original.parent/'Cargo.toml',crate/'Cargo.toml')
    (crate/'build.rs').unlink(missing_ok=True)
    if src.exists():
        shutil.rmtree(src)


def calls(abi):
    # Log the first completed call to each generated binding in each
    # process. Do not edit the binding, the adapter or any test.
    code=['use super::dt_bindings::ffi as k;', 'use k::LaserError;']
    for name,args,ret in re.findall(r'pub fn (dt_\w+|cli_string)\(([^)]*)\) -> ([^\n{]+) \{',abi):
        values=', '.join(arg.split(':')[0].strip() for arg in args.split(','))
        code.append(f'''
pub fn {name}({args}) -> {ret} {{
    let result=k::{name}({values});
    static LOGGED: std::sync::Once = std::sync::Once::new();
    if result.is_ok() {{
        LOGGED.call_once(|| {{
            let dir = std::path::PathBuf::from(std::env::var_os("DT_HITS").unwrap());
            std::fs::write(dir.join("{name}"), []).unwrap();
        }});
    }}
    result
}}''')
    return '\n'.join(code)
