import re, hashlib

work = s/'integration'
copy_workspace(work)
src = work/'store'/crate/'src'
adapter = here/'oracle/adapter'
prefix = 'sc_k' if crate=='conformance' else 'sq_k'
run('clang','-std=c11','-O3','-ffp-contract=off','-c','abi/store.c','-o','store.o')
run('ar','rcs','libstore.a','store.o')
# Keep generated unsafe bindings outside the forbid(unsafe_code) crates.
binding = work/prefix
binding.mkdir(exist_ok=True)
shutil.copy(s/'abi/store.rs',binding/'lib.rs')
(binding/'Cargo.toml').write_text(f'[package]\nname="{prefix}"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="lib.rs"\n')
(binding/'build.rs').write_text(f'''fn main() {{
    println!("cargo:rustc-link-search=native={s}");
    println!("cargo:rustc-link-lib=static=store");
    println!("cargo:rerun-if-changed={s}/libstore.a");
}}''')
manifest = (rust/'store'/crate/'Cargo.toml').read_text()
(src.parent/'Cargo.toml').write_text(manifest.replace('[dependencies]', f'[dependencies]\n{prefix} = {{path="../../{prefix}"}}'))
lock = (rust/'Cargo.lock').read_text()
start = lock.index('dependencies = [',lock.index(f'name = "exact-store-{crate}"'))
lock=lock[:start]+lock[start:].replace('dependencies = [',f'dependencies = [\n "{prefix}",',1)
(work/'Cargo.lock').write_text(lock+f'\n[[package]]\nname = "{prefix}"\nversion = "0.1.0"\n')
os.environ['RUST_TEST_THREADS']='2'

bench=src.parent/'examples/lane_bench.rs'
if sys.argv[1:]==['bench']:
    bench.parent.mkdir(exist_ok=True)
    stock=(rust/'store/sqlite/src/native.rs').read_text()
    src_text=stock[stock.index('fn record_bytes('):stock.index('fn old_id(')]
    bench.write_text(src_text+(here/'oracle/bench.rs').read_text())
    output=run('cargo','run','--offline','--locked','--release','-p','exact-store-'+crate,'--example','lane_bench',cwd=work)
    print(output,end='')
    (s/'baseline.csv').write_text(output)
    sys.exit(0)
bench.unlink(missing_ok=True)

def suite(name, *args):
    log = run('cargo','test','--offline','--locked',*args,cwd=work)
    (s/(name+'.log')).write_text(log)
    results = re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored',log)
    assert results and sum(int(p) for p,_ in results)>0
    return dict(passed=sum(int(p) for p,_ in results),ignored=sum(int(i) for _,i in results))

shutil.copy(adapter/'kind.rs',src/'native/kind.rs')
for module in ['open.rs','transactions.rs']:
    shutil.copy(adapter/module,src/module)
# The final in-file test and the included test tree remain unmodified.
tail=(rust/'store/sqlite/src/native.rs').read_text().split('// The file host',1)[1]
(src/'native.rs').write_text((adapter/'native.rs').read_text()+'// The file host'+tail)
evidence['rung3']={
    'own':suite('own','--release','-p','exact-store-sqlite'),
    'debug':suite('debug','-p','exact-store-sqlite'),
    'dependent':suite('dependent','--release','-p','exact-store-file-host','--test','conformance'),
}
exec((here/'oracle/hourly.py').read_text())
exec((here/'oracle/generated.py').read_text())
exec((here/'oracle/skip.py').read_text())
