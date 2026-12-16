"""Run the private boundary checks with the same compiler as the vector gate."""
import json,os,re,subprocess
from pathlib import Path
from hashlib import sha256
from join import ieee_ties,join,select_target,native_target,WASM_TARGET

def completed(result,path,expected,negative=False):
    """An entry error or invalidated run cannot certify a mutant refusal."""
    assert result['test_report_version']==2 and result['entry_errors']==0,path
    entry,=result['entries']
    assert entry['path']==path and entry['status']=='complete' and not entry['error'],path
    cases=entry['tests']
    assert len(cases)==len({t['name'] for t in cases})==expected,path
    for status in ('passed','failed'):
        assert result[status]==sum(t['status']==status for t in cases),path
    assert result['passed']+result['failed']==expected,path
    assert result['ok']==(not negative) and (result['failed']>0)==negative,path

def record(e):
    s=Path(os.environ['S'])/'mutation-audit'
    s.mkdir(exist_ok=True)
    calls=[]
    def run(*args):
        calls.append(list(map(str,args)))
        return subprocess.check_output(args,cwd=s,env=dict(os.environ,S=str(s)),text=True).strip()
    e['rustc']=run("rustc","--version")
    assert e['rustc'].startswith('rustc 1.100.1 '),e['rustc']
    compiler=os.environ['LASER']
    body=join()
    assert e['source_sha256']==sha256(body.encode()).hexdigest()
    code=Path('oracle/boundaries.lsrk').read_text()
    names=re.findall(r'^pub fn (test_extra_\w+)\(',code,re.M)
    suite=body+'\n'+Path('oracle/shapes.lsrk').read_text()+code+'\n@export_abi\npub fn pc_replay() -> u32:\n'
    for i,name in enumerate(names):suite+=f'\tif not {name}(): return {i+1}\n'
    (s/'extra.lsrk').write_text(suite+'\treturn 0\n')
    results=json.loads(run(compiler,'test','extra.lsrk','--target=native64','--json'))
    completed(results,'extra.lsrk',len(names))
    wasm=join(target=WASM_TARGET)
    assert sha256(wasm.encode()).hexdigest()==e['targets'][WASM_TARGET]['source_sha256']
    (s/'extra_wasm.lsrk').write_text(wasm+suite[len(body):]+'\treturn 0\n')
    run(compiler,'build','extra_wasm.lsrk','--target=wasm32','--release','--lean','-o','suite.wasm')
    run('node',Path('oracle/wasm.mjs').absolute())
    e['boundary_checks']=dict(commands=calls,native=results,wasm=len(names),tests=names)
    # Also test the full source inventory. Its dormant vendor functions
    # depend on more primitives than the runtime transitive closure.
    calls=[]
    full=''.join(Path(p).read_text() for p in Path('modules').read_text().split())
    # Snapshot 006 splits the decimal records out of number. They are
    # already in the join. Resolve just that import before standalone test.
    fields='from "fields.lsrk" import base_Decimal, base_Width\n'
    assert full.count(fields)==1 and full.index('pub record base_Width:')<full.index(fields)
    flattened=full.replace(fields,'')
    for name,target in [('all',native_target()),('all_wasm',WASM_TARGET)]:
        # The full manifest includes math's dormant shader functions.
        # Supply their target constant as in the provider's shared module.
        tie='false' if ieee_ties(target) else 'true'
        header='const GM_RIGHT_TIE: bool='+tie+'\n'
        (s/(name+'.lsrk')).write_text(header+select_target(flattened,target)+Path('oracle/manifest.lsrk').read_text())
    results=json.loads(run(compiler,'test','all.lsrk','--target=native64','--json'))
    count=len(re.findall(r'^pub fn test_',Path('oracle/manifest.lsrk').read_text(),re.M))
    completed(results,'all.lsrk',count)
    run(compiler,'build','all_wasm.lsrk','--target=wasm32','--lean','--release',
        '--wasm-ld-arg','-zstack-size=1048576','-o','suite.wasm')
    run('node',Path('oracle/wasm.mjs').absolute())
    e['manifest_checks']=dict(commands=calls,native=results,wasm=count,sha256=sha256(full.encode()).hexdigest(),
                              flattened_sha256=sha256(flattened.encode()).hexdigest())
    audit=json.load(open('oracle/audit.json'))
    assert set(audit)=={p for p in Path('modules').read_text().split() if not p.startswith('vendor/')}
    assert all(not r['exit'] or (r['exit']==1 and any('equivalence' in x for x in r['rows'])) for r in audit.values())
    equivalent=sum(1 for r in audit.values() for p in r['rows'] if p.get('equivalence') and p['result']=='SURVIVED')
    faults=[p['result'] for r in audit.values() for p in r['rows']]
    pins={file:v['laser'] for file,v in audit.items()}
    e['kmutate']=dict(pins=pins,command=['python3','oracle/audit.py'],log='oracle/audit.json',
        files=len(audit),seeded=len(faults),refused=faults.count('refused'),equivalent=equivalent)
    assert faults and faults.count('refused')+equivalent==len(faults)
    print(e['rustc'],len(names),'boundary cases',e['kmutate'])
if __name__=='__main__':
    path=Path('evidence.json')
    e=json.loads(path.read_text())
    record(e)
    path.write_text(json.dumps(e,indent=2)+'\n')
