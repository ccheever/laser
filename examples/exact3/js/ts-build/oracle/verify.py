from pathlib import Path
import os,subprocess,shutil,json,re
from prepare import sources

def test(d,paths):
    command=[os.environ['LASER'],'test',*paths,'--json']
    p=subprocess.run(command,cwd=d,stdout=subprocess.PIPE)
    (d/'test-report.json').write_bytes(p.stdout)
    report=json.loads(p.stdout)
    if p.returncode or not report['ok'] or [e['path'] for e in report['entries'] if e['status']=='complete']!=paths:
        print(str(report['failures'][:5])[:400], [str(e['error'])[:300] for e in report['entries']])
        raise SystemExit(1)
    assert report['passed']==sum((d/name).read_text().count('fn test_') for name in paths)
    return dict(command='laser test '+' '.join(paths)+' --json',passed=report['passed'],arms=report['arms'],cases={e['path']:len(e['tests']) for e in report['entries']})

def verify(d):
    sources(d)
    results={}
    for name in ['sourcemap','admission','local','driver','cli']:
        for target in ['native64','wasm32']:
            args=['build',name+'.lsrk','--lean','--release','--target='+target]
            if target=='native64': args+=['--emit-abi','abi']
            out=subprocess.check_output([os.environ['LASER'],*args],cwd=d,text=True)
            (d/(name+target+'.log')).write_text(out)
            a,t=map(int,re.search(r'LEAN (\d+)/(\d+)',out).groups())
            results[name+target]=dict(command='laser '+' '.join(args),approved=a,residual=t-a)
            print(name,target,a,t-a,flush=True)
    (d/'other-build.json').write_text(json.dumps(results))
    return results

def suite(d):
    paths=['maps.lsrk','rules.lsrk','requests.lsrk','bindings.lsrk','flows.lsrk','direct.lsrk','harness.lsrk','responses.lsrk','format.lsrk']
    for f in paths: shutil.copy(Path('oracle')/f,d)
    with (d/'maps.lsrk').open('a') as f: f.write(Path('oracle/offsets.lsrk').read_text())
    with (d/'rules.lsrk').open('a') as f: f.write(Path('oracle/guards.lsrk').read_text())
    with (d/'direct.lsrk').open('a') as f: f.write(Path('oracle/fileindex.lsrk').read_text())
    with (d/'bindings.lsrk').open('a') as f: f.write(Path('oracle/local_requests.lsrk').read_text())
    with (d/'format.lsrk').open('a') as f: f.write(Path('oracle/probes.lsrk').read_text())
    flows=d/'flows.lsrk'
    flows.write_text(Path('admission.lsrk').read_text()+flows.read_text().split('\n',1)[1]+Path('oracle/prelude.lsrk').read_text())
    harness=d/'harness.lsrk'
    harness.write_text(Path('driver.lsrk').read_text()+harness.read_text().split('\n',1)[1]+Path('oracle/driver_limits.lsrk').read_text()+Path('oracle/manifest.lsrk').read_text().split('\n',1)[1])
    results=test(d,paths)
    (d/'other-tests.json').write_text(json.dumps(results))
    print(results,flush=True)
    return results
if __name__=='__main__':
    d=Path(os.environ['TMPDIR'])
    verify(d)
    suite(d)
