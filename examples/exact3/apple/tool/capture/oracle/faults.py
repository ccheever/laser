"""Keep the recorded graph intact. Add isolated sweeps for new entry points."""
import csv,hashlib,io,json,os,re,shlex,shutil,subprocess,sys
from pathlib import Path
import project
from workspace import work

def legacy():
    # Reconstruct the immutable input to the original nine sweeps. The
    # request consumer adds no dependency to any of these producers.
    order=Path('order').read_text().replace('requests.lsrk\n','')
    code='\n'.join(Path(p).read_text() for p in order.splitlines())
    pin=os.environ['K_PIN']
    sha=hashlib.sha256((pin+code+project.dependencies(code)).encode())
    for name in ['../types.lsrk','../oracle/wasm.js','order','oracle/vectors.tsv','oracle/replay.lsrk',
                 'oracle/attach.tsv','oracle/regressions.lsrk','oracle/more.tsv','oracle/vectors.py',
                 'oracle/project.py','oracle/mutate.py']:
        sha.update(order.encode() if name=='order' else Path(name).read_bytes())
    result=json.loads(Path('oracle/mutations.json').read_text())
    assert result['sha256']==sha.hexdigest(), 'capture producer graph changed, invalidate affected producer sweeps'
    assert set(result['sweeps'])=={p for p in order.splitlines() if not p.startswith('vendor/')}
    result['compiler']=pin
    return result

def files(unit):
    if unit=='url':
        return ['oracle/url.lsrk','oracle/url_cases.lsrk']
    return ['requests.lsrk','oracle/requests.lsrk','oracle/attach.tsv','oracle/request_vectors.py',
            'write.lsrk','clipboard.lsrk','providers.lsrk','oracle/regressions.lsrk',
            '../types.lsrk','order','oracle/project.py']+Path('order').read_text().splitlines()

def run(unit,mode):
    os.environ['CAP_LEAD']=os.environ['FAULT_LEAD']
    if unit=='url':
        source=Path('oracle/url.lsrk').read_text()+'\n'+Path('oracle/url_cases.lsrk').read_text()
    else:
        from request_vectors import tests
        shutil.copyfile(Path(os.environ['CAP_LEAD'])/'types.lsrk','types.lsrk')
        code='\n'.join(Path(p).read_text() for p in Path('order').read_text().splitlines())
        imports=re.findall('^from .*$',code,re.M)
        source='\n'.join(imports)+'\n'+project.dependencies(code)+re.sub('^from .*$', '',code,flags=re.M)+tests()
    count=len(re.findall('^pub fn test_at_',source,re.M))
    Path('seed.lsrk').write_text(source)
    laser=os.environ['LASER']
    subprocess.run([laser,'build','seed.lsrk','--release','--lean','--target=wasm32','-o','seed.wasm'],check=True)
    subprocess.run(['node',Path(os.environ['CAP_LEAD'])/'oracle/wasm.js','seed.wasm',str(count)],check=True)
    if mode=='full':
        sys.path.insert(0,str(Path(os.environ['CAP_LEAD'])/'oracle'))
        import native_report
        native_report.run(Path.cwd(),os.environ,'seed.lsrk',count)

def sweep(unit):
    inputs=files(unit)+['oracle/faults.py','oracle/workspace.py','../oracle/wasm.js','../oracle/native_report.py']
    graph={name:hashlib.sha256(Path(name).read_bytes()).hexdigest() for name in sorted(set(inputs))}
    if unit!='url':
        graph['projection']=hashlib.sha256(project.dependencies('\n'.join(
            Path(p).read_text() for p in Path('order').read_text().splitlines())).encode()).hexdigest()
    graph['compiler']=os.environ['K_PIN']
    cache=Path('oracle')/(unit+'-mutations.json')
    data=json.loads(cache.read_text()) if cache.exists() else {}
    if data.get('inputs')!=graph:
        prefix='if [ -n "${LANE_ROOT:-}" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/faults.py '+unit+' '
        cmd=['kmutate',files(unit)[0],'--root','.','--jobs','1','--max','16','--seed','1',
             '--fast',prefix+'fast','--run',prefix+'full']
        path=work/(unit+'-faults.tsv')
        path.unlink(missing_ok=True)
        p=subprocess.run(cmd+['--out',str(path)],env=dict(os.environ,FAULT_LEAD=str(Path('..').resolve())))
        if p.returncode not in (0,1) or not path.exists(): raise RuntimeError('failed sweep '+unit)
        data=dict(command=shlex.join(cmd),inputs=graph,report=path.read_text())
        cache.write_text(json.dumps(data,indent=2)+'\n')
    rows=list(csv.DictReader(io.StringIO(data['report']),delimiter='\t'))
    assert rows and len(rows)<=16 and all(r['file']==files(unit)[0] for r in rows)
    missed=[r for r in rows if r['result']!='refused']
    if missed: raise ValueError(missed)
    return dict(command=data['command'],compiler=graph['compiler'],seeded=len(rows),refused=len(rows),cache=str(cache))

if __name__=='__main__': run(*sys.argv[1:])
