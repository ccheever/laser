import rows, compare, capture, headers as header_source, traces, live, mutations, integrate, join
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

def program(subject=None):
    state=P(env.get('CE_ENGINE','..'))/'state/support/prerequisites.lsrk'
    headers=state.read_text()
    external=headers[:headers.index('pub fn base_ceilf')]+headers[headers.index('const CE_BAD:'):headers.index('// A pair sorts')]
    clock=(state.parents[1]/'clock_arm.lsrk').read_text()
    external+=clock[:clock.index('const CE_STATE_PLAIN')]
    assert P('support/fire.lsrk').read_text() in P('vendor/engine/core-plan/clocks/timers.lsrk').read_text()
    if not subject or subject in ("header_rows","header_batch"):
        assert P('support/headers.lsrk').read_text()==header_source.selected()
        external+=header_source.base()
    assert P('support/haptic.lsrk').read_text() in P('vendor/plan/sources.lsrk').read_text()
    required={'support/haptic.lsrk','support/fire.lsrk',str(subject)+'.lsrk'}
    if subject in ('header_rows','header_batch'):
        required.update(('support/headers.lsrk','kept.lsrk','header_rows.lsrk','header_batch.lsrk'))
    if subject=='surface': required.add('facts.lsrk')
    paths=[P(p) for p in P('join.list').read_text().splitlines() if not subject or p in required]
    modules='\n'.join(p.read_text() for p in paths)
    # The lead resolves imports once in the joined archive. Use the same
    # declarations for the isolated replay and in each mutation copy.
    types=(state.parents[2]/'types.lsrk').read_text()
    for name in sorted(set(re.findall(r'^from "types.lsrk" import (\w+)$',modules,re.M))):
        start=types.index('pub record '+name+':')
        external+=types[start:types.index('\n\n',start)]+'\n'
    modules=modules.replace('from "header_rows.lsrk" import ce_data_header_spans','')
    return external+'\n'+re.sub(r'^from "types.lsrk" import \w+$','',modules,flags=re.M)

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
    subject=env.get('CE_SUBJECT') if 'mutant' in sys.argv else None
    body=program(subject)
    by_file={'subscriptions':P('oracle/sample_tests.lsrk').read_text()+'\n'+samples(),'ibex_carrier':traces.carrier(report)}
    for f in ('facts','kept','clock','replies','delivery','authority','visits','surface'):
        path=P('oracle/'+f+'_tests.lsrk')
        if path.exists(): by_file[f]=path.read_text()
    for module in ('header_batch','header_rows'):
        by_file[module]=P('oracle/headers_tests.lsrk').read_text()
    if subject:
        if subject=='facts': by_file[subject]+=live.tests(report).split('\tif not ce_data_replay_sample')[0]+'\treturn true\n'
        probe(body+by_file[subject])
        return
    tests='\n'.join(dict.fromkeys(by_file.values()))+'\n'+live.tests(report)+P('oracle/header_tests.lsrk').read_text()+capture.tests(report)
    report['rustc']=run('rustc','--version').strip()
    build(body)
    for f in [src/'data/subscriptions.rs',P('oracle/samples.rs'),P('oracle/bench.rs')]:
        shutil.copy(f,tmp)
    if 'bench' in sys.argv:
        run('rustc','--edition=2021','-O','samples.rs','--cfg','bench','-L','.','-lstatic=data','-o','bench')
        print(run('./bench'))
        return
    snapshots=P(env.get('CE_BASE_SNAPSHOTS','../../../base/snapshot'))
    releases=sorted(p for p in snapshots.iterdir() if p.name.isdigit())
    copies={}
    for path in P('vendor/base').rglob('*.lsrk'):
        name=path.relative_to('vendor/base').parts[1:]
        matched=[p.name for p in releases if p.joinpath(*name).exists() and p.joinpath(*name).read_bytes()==path.read_bytes()]
        assert releases[-1].name in matched,(path,matched)
        copies[str(path)]=matched
        print('base',path,matched,flush=True)
    assert copies
    report['base']=copies
    shutil.copy('repro/host_update.lsrk',tmp)
    refusal=run(laser,'check','host_update.lsrk',fail=True)
    assert 'LSR0105' in refusal and 'function parameters require a private function' in refusal,refusal
    report['host_update']=refusal.split('LSR0105')[-1].strip()
    compare.compare(tmp,rust,run,report)
    rows.check(tmp,laser,run,report)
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
    mutations.check(report,program,by_file,probe)
    join.assemble(tmp,report)
    integrate.exercise(tmp,rust,report)
    report['rung3']='blocked by stock contract, scene mirror and native development failures'
    print(report['rung3'])
    P('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
    print(report['replay'],report['native64'],report['wasm32'])
if __name__=='__main__':
    main()
