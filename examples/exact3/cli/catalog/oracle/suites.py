"""Run the original CLI and its real consumer against one private overlay."""
import os
from pathlib import Path
import re
import shutil
import subprocess
from integration import bindings, builder, refresh_stock, run_suite

PACKAGES = ['exact-cli', 'exact-session-verify']


def overlay(oracle, work, dest):
    src = dest/'cli/src'
    parser = oracle.parent/'parse/oracle/adapter'
    catalog = oracle.parent/'catalog/oracle/adapter'
    bindings(oracle, work, src)
    test = (src/'parse.rs').read_text().split('#[cfg(test)]', 1)[1]
    (src/'parse.rs').write_text((parser/'parse.rs').read_text()+'\n#[cfg(test)]'+test)
    (src/'help.rs').write_text('pub use crate::bridge::{parser_refusals, top, total_bytes, verb};\n')
    for name in ['catalog.rs', 'schema.rs']:
        shutil.copy(catalog/name, src)
    with (src/'lib.rs').open('a') as f:
        f.write('\nmod bridge;\nmod catalog;\n')
    for name in ['version', 'help', 'explain']:
        (src/'ops'/f'{name}.rs').write_text(f'pub use crate::catalog::{name} as run;\n')
    (src/'ops/operations.rs').write_text('pub use crate::catalog::{operations as run, row};\n')
    builder(oracle,work,'manual')
    (dest/'cli/build.rs').write_text("""fn main() {
    let root = std::path::PathBuf::from(std::env::var_os("XCLI_BUILD").unwrap());
    println!("cargo:rerun-if-env-changed=XCLI_BUILD");
    println!("cargo:rustc-link-search=native={}",root.display());
    println!("cargo:rustc-link-lib=static=manual");
    let status = std::process::Command::new(root.join("compile-table")).status().unwrap();
    if !status.success() { std::process::exit(status.code().unwrap_or(1)); }
}
""")


def prepare(tree, target):
    dest = target/'xcli'/'catalog-workspace'
    if dest.exists():
        assert (dest/'.catalog-overlay').is_file()
        shutil.rmtree(dest)
    def ignore(folder, names):
        return {'.git','target'} if Path(folder)==tree else set()
    shutil.copytree(tree, dest, symlinks=True, ignore=ignore)
    (dest/'.catalog-overlay').touch()
    refresh_stock(tree,dest)
    return dest


def suites(oracle, work, tree):
    target = Path(os.environ['CARGO_TARGET_DIR'])
    dest = prepare(tree, target)
    tmp = Path(os.environ.get('XCLI_TEST_TMPDIR', target/'t'))
    tmp.mkdir(exist_ok=True,parents=True)
    os.environ.update(TMPDIR=str(tmp), EXACT3_FEEDBACK_CONFIG_DIR=str(work/'config'),
                      CARGO_PROFILE_DEV_DEBUG='0', EXACT_SESSION_TEST_PREBUILT='1',
                      RUST_TEST_THREADS='2', EXACT_VERIFY_TEST_BINARY=str(target/'debug'/'exact'))
    os.environ.pop('EXACT_BLESS', None)
    os.environ.pop('XCLI_BUILD', None)
    runs = {}
    for label in ('stock','adapter'):
        if label=='adapter':
            os.environ['XCLI_BUILD']=str(work)
            overlay(oracle,work,dest)
        for path in [*(tree/'cli/tests').rglob('*'), tree/'session/verify/tests/cli.rs']:
            if path.is_file():
                assert path.read_bytes()==(dest/path.relative_to(tree)).read_bytes(), path
        runs[label]={}
        for package in PACKAGES:
            name='catalog-'+label
            r=run_suite(dest,package,name,target)
            log=(target/'xcli'/f'{name}-{package}.log').read_text()
            cases=sorted(re.findall(r'^test (.+?) \.\.\. (ok|FAILED|ignored)',log,re.M))
            assert r['passed'] and len(cases)==r['passed']+r['failed']+r['ignored']
            assert bool(r['exit'])==bool(r['failed'])
            r['cases']=cases
            runs[label][package]=r
    for package in PACKAGES:
        a,b=(runs[label][package] for label in ('stock','adapter'))
        b['same_test_outcomes']=a['cases']==b['cases'] and a.get('output')==b.get('output')
    return runs
