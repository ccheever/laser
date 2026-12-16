"""An end-to-end diagnostic for a test-only workload, never a release comparison."""
import json, os, platform, re, shutil, statistics, subprocess, time
from pathlib import Path
from publication import inventory

def measure(w,rust):
    tree=w/'linked'
    assert tree.resolve()!=rust.resolve()
    trace=w/'siblings.log'
    # This is the executable used by the joined probe immediately before
    # this command. Recompile only the stock Rust side, with the same profile.
    binary=Path(re.search(r'Running tests/route_requests.rs \((.*)\)',trace.read_text())[1])
    assert binary.is_relative_to(w/'linked-target') and binary.is_file()
    provider=w/'provider-requests'
    shutil.copy(binary,provider)
    env=dict(os.environ,CARGO_TARGET_DIR=str(w/'linked-target'),CARGO_PROFILE_TEST_DEBUG='0',RUST_TEST_THREADS='2')
    prefix=[]
    if platform.system()=='Darwin':
        prefix=['sandbox-exec','-p','(version 1)(allow default)(deny network*)']
    cmd=prefix+['cargo','test','--offline','--locked','--no-run','--message-format=json','-p','exact-static-web','--test','route_requests']
    files=['web/src/lib.rs','web/build.rs','web/src/route_requests.rs','web/src/routing_linked.rs']
    saved={f:(tree/f).read_bytes() for f in files}
    try:
        for f in files[:-1]:shutil.copyfile(rust/f,tree/f)
        (tree/files[-1]).unlink()
        build=subprocess.run(cmd,cwd=tree,env=env,check=True,text=True,stdout=subprocess.PIPE)
        binary,=[Path(msg['executable']) for msg in map(json.loads,build.stdout.splitlines())
                 if msg.get('executable') and msg['target']['name']=='route_requests']
        assert binary.read_bytes()!=provider.read_bytes()
        def ceilings(text):
            return sorted(re.findall(r'(?m)^.*?-site/(.*? (?:raw|brotli): \d+ exceeds \d+)$',text))
        failures=ceilings(Path('oracle/failures/stock.txt').read_text())
        assert failures
        expected=json.loads(Path('oracle/publication.json').read_text())
        def run(label):
            site=w/'measured-site'
            if site.exists():shutil.rmtree(site)
            env['EXACT_ROUTE_REQUESTS_OUT']=str(site)
            log=w/('measured-'+label+'.log')
            with log.open('w') as out:
                start=time.perf_counter_ns()
                child=subprocess.Popen(prefix+[str(binary if label=='stock' else provider),
                    '--exact','publish_route_requests'],cwd=tree/'web',env=env,stdout=out,stderr=subprocess.STDOUT)
                _,status,usage=os.wait4(child.pid,0)
                elapsed=time.perf_counter_ns()-start
                child.returncode=os.waitstatus_to_exitcode(status)
            raw=log.read_text()
            assert child.returncode==101 and ceilings(raw)==failures and inventory(site)==expected,raw[-1800:]
            return dict(elapsed_ns=elapsed,cpu_s=usage.ru_utime+usage.ru_stime,
                        peak_rss_bytes=usage.ru_maxrss*(1 if platform.system()=='Darwin' else 1024))
        data=dict(workload='publish_route_requests',profile='Cargo test, debug=0, release K with history, expressions, mutation and routespec',
                  machine=platform.platform(),rustc=subprocess.check_output(['rustc','--version'],text=True).strip(),pin=env['EXACT3_PIN'],laser=env['K_PIN'],stock_build=cmd,
                  matched_files=len(expected),failed_ceilings=len(failures),pairs=[])
        for i in range(4):
            order=['stock','providers'] if i%2==0 else ['providers','stock']
            pair={'order':order}
            for name in order:
                pair[name]=run(name)
                print(name,pair[name],flush=True)
            data['pairs'].append(pair)
        for metric in ['elapsed_ns','cpu_s','peak_rss_bytes']:
            ratios=[p['providers'][metric]/p['stock'][metric] for p in data['pairs']]
            data[metric+'_ratio']=dict(minimum=min(ratios),median=statistics.median(ratios),maximum=max(ratios))
        Path('publication-cost.json').write_text(json.dumps(data,indent=2)+'\n')
    finally:
        for f,body in saved.items():(tree/f).write_bytes(body)
