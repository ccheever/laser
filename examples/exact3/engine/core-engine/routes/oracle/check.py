import cases as trace_cases
import providers
import hashlib, json, os, platform, re, struct, subprocess, sys
from pathlib import Path as P

laser=os.environ['LASER']
work=P(os.environ['TMPDIR']).resolve()
abi=work/'abi'
abi.mkdir(exist_ok=True)
tree=work/'tree'
pkg=P('engine/core-engine')
rust=P(os.environ.get('RUST_TREE','.')).resolve()
mode=sys.argv[1] if len(sys.argv)>1 else 'check'
report={'host':platform.platform(),'rust_pin':os.environ['EXACT3_PIN'],'compiler':os.environ['K_PIN'],'rungs':{}}
stage={}
def run(*cmd,cwd=work):
    name=' '.join(map(str,cmd)).replace(laser,'laser').replace(str(work)+'/','')
    print(name,flush=True)
    stage.setdefault('commands',[]).append(name)
    p=subprocess.run(cmd,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    if p.returncode: raise RuntimeError(p.stdout[-3000:])
    return p.stdout

def source():
    return providers.deps().replace('  ','\t')+'\n'.join(P(p).read_text() for p in P('join.list').read_text().splitlines())+'\n'

def build():
    global stage
    stage=report['rungs'][1]={}
    src=work/'routes.lsrk'
    src.write_text(source())
    report['source_sha256']=hashlib.sha256(src.read_bytes()).hexdigest()
    for arch in ['native64','wasm32']:
        flags=['--lean','--target='+arch]
        data=json.loads(run(laser,'verify',src,*flags,'--json'))
        assert data['ok'] and data['lean_certify_ok']
        n=data['lean_approved_sites']
        stage[arch]=dict(approved=n,residual=data['lean_total_sites']-n)
        args=['-o',work/'routes.wasm'] if arch=='wasm32' else ['--emit-abi',abi,'--static-lib',abi/'libroutes.a']
        run(laser,'build',src,*flags,'--release',*args)

def oracle(bench=False):
    body=(rust/pkg/'src/covered.rs').read_text()
    start=body.index("fn covered<'a>")
    code=P('oracle/standalone.rs').read_text()+body[start:body.index('\n}',start)+2]+'\n'+P('oracle/coverage.rs').read_text()
    args=[]
    if bench:
        code+=P('oracle/bench.rs').read_text()
        args=['--cfg','bench','-L','abi','-lstatic=routes']
    (work/'selector.rs').write_text(code)
    run('rustc','--edition=2021','-O','selector.rs',*args)
    return run('./selector')

def words(values,width='I'):
    return 'b"'+''.join('\\x%02x'%x for x in struct.pack('<'+str(len(values))+width,*values))+'"'

def replay():
    cases=[]
    for line in P('oracle/coverage.jsonl').read_text().splitlines():
        t,a,b,rows,result=json.loads(line)
        cases.append(f'ce_routes_check_coverage(tabs: {str(bool(t)).lower()}, start: {a}, end: {b}, data: {words(rows)}, expected: {words(result)})')
    cases.extend(trace_cases.expressions(words))
    body=P('oracle/replay.lsrk').read_text()+P('oracle/tests.lsrk').read_text()
    body+=''.join(p.read_text()+'\n' for p in sorted(P('oracle').glob('*_test.lsrk')))
    for i in range(0,len(cases),8):
        body+=f'\npub fn test_ce_routes_rows_{i}() -> bool:\n'
        for case in cases[i:i+8]:
            body+='\tif not '+case+': return false\n'
        body+='\treturn true\n'
    return body

def main():
    global stage
    report['rustc']=run('rustc','--version').strip()
    report['laser']=run(laser,'--version').strip()
    assert report['compiler'] in report['laser']
    if mode=='refresh':
        P('oracle/coverage.jsonl').write_text(oracle())
        return
    if mode!='mutant': build()
    stage=report['rungs'][2]={}
    if mode=='bench':
        print(oracle(True))
        return
    if mode=='check':
        assert oracle()==P('oracle/coverage.jsonl').read_text()
    suite=work/'suite.lsrk'
    suite.write_text(source()+replay())
    result=run(laser,'test',suite,'--json')
    stage['tests']=json.loads(result)
    assert stage['tests']['ok'] and stage['tests']['passed']>0
    print(result[:650])
    stage['coverage_vectors']=len(P('oracle/coverage.jsonl').read_text().splitlines())
    if mode=='check':
        P('evidence.json').write_text(json.dumps(report,indent=2)+'\n')

if __name__=='__main__': main()
