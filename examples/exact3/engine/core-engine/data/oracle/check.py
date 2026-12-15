import traces
import os, json, subprocess, sys, shutil, platform, hashlib, re
from pathlib import Path as P

env = os.environ
tmp = P(env['TMPDIR']).resolve()
laser = env['LASER']
rust = P(env['RUST_TREE']).resolve()
src = rust/'engine/core-engine/src'
report = {'host':platform.platform(), 'compiler':env['K_PIN'], 'rust':env['EXACT3_PIN'], 'commands':[]}

def run(*args, cwd=tmp, fail=False):
    p = subprocess.run(args,cwd=cwd,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    cmd = ' '.join(map(str,args)).replace(laser,'$LASER').replace(str(tmp),'$TMP').replace(str(rust),'$RUST_TREE').replace(str(P('..').resolve()),'..')
    report['commands'].append(dict(cmd=cmd,status=p.returncode))
    if (p.returncode==0)==fail:
        print(cmd,p.stdout[-3000:])
        raise RuntimeError(cmd)
    return p.stdout

def samples():
    text=P('oracle/samples.tsv').read_text()
    table=dict(Accepted=0,AppRefused=16,OwnerGone=8,Dropped=4,CommitRefused=15,Cancelled=14)
    out=['pub fn test_ce_data_samples() -> bool:', '\tvar a: FixedArray[u64,7]=fixed_new()']
    for row in text.splitlines():
        i,t,s,ok,m,v,ticket,seq,n=row.split()
        out.append(f'\tif not ce_data_replay_sample(edit rows: a.as_mut_slice(), i: {i}, t: {t}, s: {s}, ok: {ok}, mode: {m}, verdict: {table[v]}, ticket: {ticket}, seq: {seq}, changed: {n}): return false')
    report['samples']=len(out)-2
    return '\n'.join(out+['\treturn true',''])

def program():
    state=P(env.get('CE_ENGINE','..'))/'state/support/prerequisites.lsrk'
    external='\n'.join(l for l in state.read_text().splitlines() if l.startswith('const EA_'))
    return external+'\n'+'\n'.join(P(p).read_text() for p in P('join.list').read_text().splitlines())

def probe(body, fail=False):
    (tmp/'probe.lsrk').write_text(body)
    result=json.loads(run(laser,'test','probe.lsrk','--json',fail=fail))
    if fail:
        assert result['failed'] and not result['fuel_exhausted'],result
    else:
        assert result['passed'] and len(result['arms'])==3 and result['ok'],result
    return result

def build(body):
    (tmp/'data.lsrk').write_text(body)
    report['sha256']=hashlib.sha256(body.encode()).hexdigest()
    for arch,flags in [('native64',['--static-lib','libdata.a','--emit-abi','abi']),('wasm32',['-o','data.wasm'])]:
        b=json.loads(run(laser,'build','data.lsrk','--release','--lean','--target='+arch,*flags,'--json'))
        report[arch]=dict(approved=b['lean_approved'],residual=b['lean_total']-b['lean_approved'])
    assert env['K_PIN'][:12] in (tmp/'abi/data.rs').read_text()

def main():
    body=program()
    tests=P('oracle/sample_tests.lsrk').read_text()+'\n'+samples()+traces.carrier(report)
    if 'mutant' in sys.argv:
        if env.get('CE_SUBJECT')=='subscriptions': tests=P('oracle/sample_tests.lsrk').read_text()+'\n'+samples()
        if env.get('CE_SUBJECT')=='ibex_carrier': tests=traces.carrier(report)
        probe(body+tests)
        return
    report['rustc']=run('rustc','--version').strip()
    build(body)
    for f in [src/'data/subscriptions.rs',P('oracle/samples.rs'),P('oracle/bench.rs')]:
        shutil.copy(f,tmp)
    if 'bench' in sys.argv:
        run('rustc','--edition=2021','-O','samples.rs','--cfg','bench','-L','.','-lstatic=data','-o','bench')
        print(run('./bench'))
        return
    run('rustc','--edition=2021','-O','samples.rs')
    assert run('./samples')==P('oracle/samples.tsv').read_text()
    for f in [src/'ibex_carrier.rs',P('oracle/carrier.rs')]:
        shutil.copy(f,tmp)
    run('rustc','--edition=2021','-O','carrier.rs')
    assert run('./carrier')==P('oracle/carrier.tsv').read_text()
    result=probe(body+tests)
    report['replay']={k:result[k] for k in ('passed','arms','failed')}
    run(laser,'build','probe.lsrk','--lean','--release','--target=wasm32','-o','probe.wasm')
    report['wasm_tests']=int(run('node',P('../oracle/wasm_test.js').resolve(),'probe.wasm'))
    assert report['wasm_tests']==result['passed']
    report['rejected']=[]
    for before,after in [('previous+1','previous+2'),('d[2]==64','d[2]==63')]:
        assert body.count(before)==1
        probe(body.replace(before,after)+tests,True)
        report['rejected'].append(before)
    P('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
    print(report['replay'],report['native64'],report['wasm32'])
if __name__=='__main__':
    main()
