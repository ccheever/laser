"""Replay the storage and calculation units separately from older suites."""
import hashlib, json, os, runpy, subprocess, sys
from pathlib import Path
here=Path(__file__).resolve().parent
runner=runpy.run_path(str(here/'run.py'))
from focus import focus
from test_report import complete

def inputs(unit):
    name=here/(unit+'_tests.lsrk')
    tests=name.read_text()
    if unit=='rows':
        fixture=(here/'extended.lsrk').read_text()
        tests+=fixture[fixture.index('fn ks_grid_piece'):fixture.index('fn ks_grid_constructed')]
        tests+=fixture[fixture.index('@export_abi\nfn test_ks_grid_links'):fixture.index('@export_abi\nfn test_ks_grid_shape')]
    cases=[]
    for i,row in enumerate((here/'vectors.txt').read_text().splitlines()):
        value=bytes.fromhex(row.split()[1])
        if value[0]!={'store':8,'rows':10,'resolve':7}[unit]: continue
        word=''.join('\\x%02x'%c for c in value)
        cases.append(f'@export_abi\nfn test_ks_grid_{unit}_{i}() -> bool:\n\tfacets fuel\n\treturn ks_grid_{unit}_vector(b"{word}")\n')
    assert cases
    return tests,cases

def source(unit,fast):
    tests,cases=inputs(unit)
    tests+='\n'+'\n'.join(cases[::10] if fast else cases)
    marker='\n// grid table checks\n'
    return focus(runner['code']()+marker,marker,tests).rstrip()+'\n'+tests

def digest(unit):
    h=hashlib.sha256(os.environ['K_PIN'].encode())
    for path in (Path(__file__),here/'run.py',here/'linkage.py',here/'vectors.txt',here.parent/(unit+'.lsrk'),
                 here.parents[1]/'oracle/focus.py',here.parents[1]/'oracle/test_report.py'):
        h.update(path.read_bytes())
    for fast in [True,False]:
        h.update(source(unit,fast).encode())
    return h.hexdigest()

def audit(lead,unit):
    for fast in (True,False):
        path=lead.work/(unit+('_fast' if fast else '_replay')+'.lsrk')
        path.write_text(source(unit,fast))
        meta=json.loads(lead.run(lead.laser,'test',path,'--json'))
        assert meta['ok'] and meta['arms']==lead.arms and meta['passed']
    wasm=path.with_suffix('.wasm')
    lead.run(lead.laser,'build',path,'--release','--lean','--target=wasm32','-o',wasm,'--json')
    executed=json.loads(lead.run('node','oracle/wasm.mjs',wasm))
    assert len(executed)==meta['passed']
    lead.stage[unit]=dict(arms=meta['arms'],passed=meta['passed'],wasm=executed)

if __name__=='__main__':
    unit=sys.argv[1]
    if len(sys.argv)>2:
        root=Path(os.environ.get('KMUTATE_ROOT',os.environ['CARGO_TARGET_DIR']))
        path=root/'grid_table.lsrk'
        path.write_text(source(unit,sys.argv[2]=='fast'))
        result=subprocess.run([os.environ['LASER'],'test',path,'--json'],capture_output=True,text=True)
        info=json.loads(result.stdout)
        if info.get('entry_errors') or not info.get('ok'):print(result.stdout[:900], result.stderr[:300])
        complete(info,[path],result.returncode!=0)
        assert info['arms']==['native-o3','native-asan-ubsan','pilot']
        print(unit,info['passed'],info['failed'])
        sys.exit(result.returncode)
    path=here/'sweeps'/(unit+'.tsv')
    cmd='python3 -B grid/oracle/arena.py '+unit
    current=digest(unit)
    result=subprocess.run(['kmutate','grid/'+unit+'.lsrk','--root','.','--max','40','--jobs','2','--timeout','45',
                           '--out',str(path),'--fast',cmd+' fast','--run',cmd+' all'])
    assert result.returncode in (0,1) and path.exists() and digest(unit)==current
    path.with_suffix('.sha256').write_text(current+'\n')
