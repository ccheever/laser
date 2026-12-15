"""Bypass the payload and ported storage bodies in a disposable copy of the pinned workspace."""
import os, shutil, subprocess, sys, re, json
from pathlib import Path
work = Path.cwd()
original = Path(os.environ['RUST_TREE']).resolve()
tree = work/('overlay-'+sys.argv[1])
here = Path(__file__).resolve().parent
if not tree.exists():
    shutil.copytree(original, tree, symlinks=True, ignore=shutil.ignore_patterns('.git','target','__pycache__'))
    subprocess.run(['git','init','-q'], cwd=tree,check=True)
    subprocess.run(['git','add','-f','.'], cwd=tree,check=True)
base=tree/'toolchain'
for path in ['toolchain/src','toolchain/tests']:
    shutil.copytree(original/path,tree/path,dirs_exist_ok=True)
shutil.copyfile(here/'payload.rs',base/'src/payload.rs')
shutil.copyfile(work/'xtc.rs',base/'src/xtc.rs')
with (base/'src/lib.rs').open('a') as f:
    f.write('\n#[allow(dead_code, unused_imports)]\nmod xtc;\n')
(base/'build.rs').write_text('''fn main() {
    let dir = std::env::var("XTC_LIB").unwrap();
    println!("cargo:rerun-if-env-changed=XTC_LIB");
    println!("cargo:rustc-link-search=native={dir}");
    println!("cargo:rustc-link-lib=static=xtc");
    println!("cargo:rerun-if-changed={dir}/libxtc.a");
}
''')
sys.path.insert(0,str(here.parent.parent/'storage/oracle'))
from overlay import install,replace
install(base)
sys.path.insert(0,str(here.parent.parent/'transport/oracle'))
from transport_overlay import install_transport
install_transport(base,replace)
sys.path.insert(0,str(here.parent.parent/'signing/oracle'))
from signing_overlay import install_signing
install_signing(base,replace)
sys.path.insert(0,str(here.parent.parent/'archive/oracle'))
from archive_overlay import install_archive
install_archive(base,replace)
sys.path.insert(0,str(here.parent.parent/'origin/oracle'))
from origin_overlay import install_origin
install_origin(base,replace)
sys.path.insert(0,str(here.parent.parent/'client/oracle'))
from client_overlay import install_client
install_client(base,replace)
sys.path.insert(0,str(here.parent.parent/'catalog/oracle'))
from catalog_overlay import install_catalog
install_catalog(base,replace)
from audit import instrument,audit
required,fingerprint=instrument(work/'xtc.rs',base/'src')
from skip import probe
controls=probe(work,base/'src/xtc.rs',required,fingerprint)
env=os.environ.copy()
env['XTC_LIB']=str(work)
env.setdefault('CARGO_HOME',str(Path.home()/'.cargo'))
env.setdefault('RUSTUP_HOME',str(Path.home()/'.rustup'))
env['HOME']=str(work/'tmp')
status=0
dependent=sys.argv[1]
assert dependent in ('exact-cli','exact-static-web')
for crate in ['exact-toolchain',dependent]:
    extra=['--features','packed-toolchain'] if crate=='exact-static-web' else []
    calls=work/(crate+'.calls')
    calls.write_text('')
    env['XTC_CALLS']=str(calls)
    storage=work/(crate+'.storage.calls')
    storage.write_text('')
    env['XTC_STORAGE_CALLS']=str(storage)
    symbols=work/(crate+'.symbols')
    symbols.write_text('')
    env['XTC_SYMBOLS']=str(symbols)
    fetch=work/(crate+'.fetch.symbols')
    fetch.write_text('')
    env['XTC_FETCH_SYMBOLS']=str(fetch)
    env['RUST_TEST_THREADS']='1' if crate=='exact-cli' else '2'
    if crate=='exact-cli':
        env['TMPDIR']=str(Path(env['XTC_SESSION_TMP']).resolve())
        Path(env['TMPDIR']).mkdir(parents=True,exist_ok=True)
    compression=work/(crate+'.compression.calls')
    compression.write_text('')
    env['XTC_COMPRESS_CALLS']=str(compression)
    cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p',crate]+extra
    log=work/(crate+'.log')
    with log.open('w') as stream:
        result=subprocess.run(cmd,cwd=tree,env=env,stdout=stream,stderr=subprocess.STDOUT)
    text=log.read_text(errors='replace')
    tests=re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',text)
    hits=calls.read_text().splitlines()
    store_hits=storage.read_text().splitlines()
    summary=dict(storage_calls=len(store_hits),
                 storage_cases=sorted({t for t in store_hits if 'bounded_read_tests::' in t}),
                 command=' '.join(cmd),exit=result.returncode,
                 passed=sum(int(t[0]) for t in tests),failed=sum(int(t[1]) for t in tests),
                 ignored=sum(int(t[2]) for t in tests),calls=len(hits),
                 payload_cases=sorted(set(t for t in hits if 'payload_tests::' in t)),
                 failures=[line for line in text.splitlines() if ' ... FAILED' in line])
    summary.update(audit(symbols,required,fingerprint))
    if crate=='exact-toolchain':
        from collections import Counter
        summary['binding_controls']=controls
        if result.returncode==0:
            from cases import collect
            try:
                cases=collect(work,base,env,text,required,fingerprint)
                summary['archive_cases']=cases
                if any(row['unreached_cases'] for row in cases.values()):status=1
            except Exception as exc:
                summary['archive_case_error']=str(exc)[-1200:]
                status=1
        case='payload_tests::seeded_archive_limit_covers_tar_and_gzip_bytes'
        n=compression.read_text().splitlines().count(case)
        summary['archive_limit_calls']=n
        if n!=7 or len(summary['payload_cases'])<8:status=1
        if n:summary['payload_cases']=sorted(set(summary['payload_cases'])|{case})
        trace=Counter(fetch.read_text().splitlines())
        summary['fetch_test']=dict(sorted(trace.items()))
        if (trace['xtc_http_attempt']!=35 or trace['xtc_transport_route']!=10 or trace['xtc_transport_ca']!=5
            or trace['xtc_transport_step']<20 or trace['xtc_transport_url']!=5 or trace['xtc_http_step']<5
            or trace['xtc_transport_name']<5 or trace['xtc_http_validate_origin_url']<6):
            status=1
    if result.returncode:
        summary['output']=text[-1500:]
        summary['sample']=[line[:400] for line in text.splitlines()
                           if 'panicked at' in line or line.startswith('error')][:6]
    print(json.dumps(summary), flush=True)
    if crate=='exact-toolchain' and summary['unreached']:
        status=1
    if crate==dependent and not summary['symbols']:
        status=1
    if result.returncode or not tests or (crate=='exact-toolchain' and (not hits or not store_hits or len(summary['payload_cases'])<9)):
        status=1
sys.exit(status)
