import rows, compare, capture, headers as header_source, traces, live, mutations, integrate, join
import os, json, subprocess, sys, shutil, platform, hashlib, re
from pathlib import Path as P

env = os.environ
tmp = P(env['TMPDIR']).resolve()
laser = env['LASER']
rust = P(env['RUST_TREE']).resolve()
src = rust/'engine/core-engine/src'
report = {'host':platform.platform(), 'compiler':env['K_PIN'], 'rust':env['EXACT3_PIN'], 'commands':[]}

def run(*args, cwd=None, fail=False):
    if cwd is None: cwd=tmp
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
    out=['pub fn test_ce_data_samples() -> bool:', '\tvar a: FixedArray[u64,10]=fixed_new()']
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
    if subject in ('surface','paths'): required.add('facts.lsrk')
    paths=[P(p) for p in P('join.list').read_text().splitlines() if not subject or p in required]
    modules='\n'.join(p.read_text() for p in paths)
    # The lead resolves imports once in the joined archive. Use the same
    # declarations for the isolated replay and in each mutation copy.
    engine=state.parents[2]
    imports=re.findall(r'^from "\.\./shared/(\w+\.lsrk)" import',modules,re.M)
    providers=[]
    for name in dict.fromkeys(imports):
        provider=(engine/'shared'/name).read_text()
        # As in the lead join, only the callers of arena loans are exported.
        providers.append(re.sub(r'^pub (fn .*Arena\[)',r'\1',provider,flags=re.M))
    if 'services.lsrk' in imports:
        owner=(engine/'state/state.lsrk').read_text()
        start=owner.index('fn ce_publication_new(')
        providers.append(owner[start:owner.index('\n\n',start)])
    if 'journal_store.lsrk' in imports:
        journal=(engine/'state/journal.lsrk').read_text()
        providers.append(journal[journal.index('const CE_STATE_TURN_WORDS:'):journal.index('// Fill a candidate batch')])
    modules='\n'.join(providers+[modules])
    types=(engine/'types.lsrk').read_text()
    for block in types.split('\n\n'):
        name=re.search(r'^pub record (\w+):',block,re.M)
        if name and re.search(r'\b'+name[1]+r'\b',modules):
            external+=block+'\n'
    return external+'\n'+re.sub(r'^from "[^"]+" import .+$','',modules,flags=re.M)

def probe(body, fail=False):
    (tmp/'probe.lsrk').write_text(body)
    result=json.loads(run(laser,'test','probe.lsrk','--json',fail=fail))
    assert result['test_report_version']==2 and not result['entry_errors'],result
    entry,=result['entries']
    assert entry['path']=='probe.lsrk' and entry['status']=='complete' and entry['tests'],entry
    assert all(t['status'] in ('passed','failed') for t in entry['tests']),entry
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

def replays(subject):
    by_file={}
    if subject in (None,'subscriptions'):
        by_file['subscriptions']=P('oracle/sample_tests.lsrk').read_text()+'\n'+samples()
    if subject in (None,'ibex_carrier'):
        by_file['ibex_carrier']=traces.carrier(report)
    for f in ('facts','kept','clock','replies','delivery','authority','visits','surface','conditional_map','paths','turns','header_batch','header_rows'):
        if subject and f!=subject: continue
        name='headers' if f.startswith('header_') else f
        by_file[f]=P('oracle/'+name+'_tests.lsrk').read_text()
    if subject=='facts': by_file[subject]+=live.tests(report).split('\tif not ce_data_replay_sample')[0]+'\treturn true\n'
    return by_file

def main():
    subject=env.get('CE_SUBJECT') if 'mutant' in sys.argv else None
    body=program(subject)
    by_file=replays(subject)
    if subject:
        probe(body+by_file[subject])
        return
    tests='\n'.join(dict.fromkeys(by_file.values()))+'\n'+live.tests(report)+P('oracle/header_tests.lsrk').read_text()+capture.tests(report)
    report['rustc']=run('rustc','--version').strip()
    build(body)
    if 'k-only' in sys.argv:
        print(report['native64'],report['wasm32'])
        return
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
    rows.shared(tmp,laser,run,report,program)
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
    mutations.check(report,program,by_file,probe,replays)
    print(report['replay'],report['native64'],report['wasm32'],report['generated'],flush=True)
    join.assemble(tmp,report,False)
    report['integration_status']='running'
    P('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
    integrate.exercise(tmp,rust,report)
    report['integration_status']='complete'
    report['rung3']='blocked by stock contract, scene mirror and native development failures'
    print(report['rung3'])
    # Keep the independent results if another group blocks the full graph.
    # An assembly failure still fails this command.
    try:
        join.assemble(tmp,report,True)
        report['rungs']={1:{'passed':True},2:{'passed':True},3:{'passed':False,'reason':report['rung3']}}
    finally:
        P('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
    print(report['replay'],report['native64'],report['wasm32'])
if __name__=='__main__':
    main()
