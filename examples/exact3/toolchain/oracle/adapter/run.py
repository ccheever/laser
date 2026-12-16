"""Run the joined toolchain and a dependent from a disposable overlay."""
import os, subprocess, sys, re, json, tempfile
from pathlib import Path
work = Path.cwd()
original = Path(os.environ['RUST_TREE']).resolve()
tree = work/('overlay-'+sys.argv[1])
from prepare import prepare,indexed_copy
from baseline import compare,outcome,reference,run_suite,outer_results
base=prepare(original,tree,work)
stock_tmp=tempfile.TemporaryDirectory(dir=work/'tmp')
stock_root=Path(stock_tmp.name)/'reference'
indexed_copy(original,stock_root)
from audit import instrument,audit
required,fingerprint=instrument(work/'xtc.rs',base/'src')
retention=['rustc','--edition=2021','src/xtc_retention.rs','-L',str(work),'-l','static=xtc','-o',str(work/'xtc-retention')]
subprocess.run(retention,cwd=base,check=True)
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
# Both overlays use toolchain/build.rs at the same relative path. Cargo
# can reuse storage's script, which requests libstorage.a instead of libxtc.a.
env['CARGO_TARGET_DIR']=str(work/('cargo-'+dependent))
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
    # Cargo can reuse a binary whose CARGO_MANIFEST_DIR still names a
    # different checkout. The stock workspace and target live together.
    stock_env=dict(env,CARGO_TARGET_DIR=str(Path(stock_tmp.name)/'target'))
    stock=reference(work,stock_root,cmd,crate,stock_env)
    if crate==dependent:
        # The final reference run has finished. Keep its output and results,
        # then free its private target before linking the dependent overlay.
        stock_tmp.cleanup()
    log=work/(crate+'.log')
    result=run_suite(log,tree,cmd,env)
    text=outer_results(log.read_text(errors='replace'))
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
    actual=outcome(text,result.returncode)
    summary['stock']=stock[0]
    summary['matches_stock']=compare(stock,actual)
    summary['failed_names']=actual[0]['failures']
    summary.update(audit(symbols,required,fingerprint))
    if crate=='exact-toolchain':
        from collections import Counter
        summary['binding_controls']=controls
        summary['retention_bridge']='rustc --edition=2021 src/xtc_retention.rs -L $WORK -l static=xtc -o $WORK/xtc-retention'
        if result.returncode==0:
            from cases import collect
            try:
                cases=collect(work,base,env,text,required,fingerprint)
                summary['archive_cases']=cases
                separate=sum(row['passed'] for row in cases.values())
                if separate!=summary['passed']:
                    raise ValueError(f"{separate} separately logged tests for {summary['passed']} passes")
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
    if not summary['matches_stock'] or not tests or (crate=='exact-toolchain' and (not hits or not store_hits or len(summary['payload_cases'])<9)):
        status=1
sys.exit(status)
