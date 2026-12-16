"""Only implementation modules are replaced in the disposable workspace."""
import hashlib, os, re, shutil, subprocess
from pathlib import Path

filters=['hourly::storage::tests::','hourly::log_tests::']
groups=[['--lib','--',*filters,'--test-threads=2'], ['--test','hourly_prune','--','--test-threads=2']]

def install(k,mod,overlay,tree):
    dest=overlay('joined')
    folder=dest/'loop/src/hourly'
    binding=k/f'abi/{mod}.rs'
    shutil.copyfile(binding,folder/'storage_ffi.rs')
    main=folder.with_suffix('.rs')
    main.write_text(main.read_text().replace('mod logs;', 'mod storage_ffi;\nmod logs;')
                    .replace('storage::MIN_FREE_BYTES','storage_ffi::lo_storage_minimum().unwrap()'))
    for name in ('storage.rs','logs.rs'):
        src=Path('oracle/adapter')/name
        shutil.copyfile(src,folder/name)
    build=dest/'loop/build.rs'
    build.write_text(build.read_text().replace('fn main() {',f'''fn main() {{
    println!(r"cargo:rustc-link-search=native={k}");
    println!("cargo:rustc-link-lib=static={mod}");'''))
    for path in ('src/hourly/storage_tests.rs','src/hourly/log_tests.rs','tests/hourly_prune.rs'):
        assert (tree/'loop'/path).read_bytes()==(dest/'loop'/path).read_bytes()
    return dest

def cases(log):
    names=re.findall(r'^test (\S+)(?: - should panic)? \.\.\. ok$',log,re.M)
    assert len(names)==int(re.search(r'test result: ok\. (\d+) passed',log)[1])>0,log[-1500:]
    return sorted(names)

profile=['--config','profile.test.package.exact-loop.codegen-units=13']

if __name__=='__main__':
    from check import tree,cargo,overlay
    dest=install(Path(os.environ['W']),'full',overlay,tree)
    for args in groups:
        subprocess.run(cargo+profile+args,cwd=dest,check=True)
