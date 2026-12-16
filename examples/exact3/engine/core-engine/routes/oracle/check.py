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
report={'host':platform.platform(),'rust_pin':os.environ['EXACT3_PIN'],'compiler':os.environ.get('K_PIN') or os.environ['LASER_PIN'],'rungs':{}}
stage={}
def run(*cmd,cwd=work):
    name=' '.join(map(str,cmd)).replace(laser,'laser').replace(str(work)+'/','')
    print(name,flush=True)
    stage.setdefault('commands',[]).append(name)
    p=subprocess.run(cmd,cwd=cwd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    if p.returncode: raise RuntimeError(p.stdout[-3000:])
    return p.stdout

def source():
    return providers.deps().replace('  ','\t')+providers.shared('visit_store','shown','commands')+providers.join(P('join.list').read_text().splitlines())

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
    body+=providers.take('vendor/engine/product.lsrk','ce_product_tabs').replace('  ','\t')+P('oracle/links.lsrk').read_text()
    body+=''.join(p.read_text()+'\n' for p in sorted(P('oracle').glob('*_test.lsrk')))
    for i in range(0,len(cases),8):
        body+=f'\npub fn test_ce_routes_rows_{i}() -> bool:\n'
        for case in cases[i:i+8]:
            body+='\tif not '+case+': return false\n'
        body+='\treturn true\n'
    return body

def dialog_edges(stage):
    body=(rust/pkg/'src/dialogs.rs').read_text()
    lookup=body[body.index('let mut by_id ='):body.index('        let dialogs = &mut self.view.dialogs;',body.index('let mut by_id ='))]
    guard=body[body.index('fn find_active_back_guard('):body.index('    pub(super) fn bind_dialog_revision')]
    code=P('oracle/dialog_edges.rs').read_text().replace('// STOCK LOOKUP',lookup).replace('// STOCK GUARD',guard)
    (work/'dialog_edges.rs').write_text(code)
    run('rustc','--edition=2021','-O','dialog_edges.rs','-L','abi','-lstatic=routes')
    roots,guards=map(int,run('./dialog_edges').split())
    assert roots>=4 and guards>=9
    stage['dialog_edges']=dict(roots=roots,guards=guards)

def lifecycle(stage):
    body=(rust/pkg/'src/dialogs.rs').read_text()
    state=body[body.index('#[derive(Default)]'):body.index('enum BackGuard')]
    state+=body[body.index('impl DialogState'):body.index('impl<const DATA')]
    methods=''
    for name in ['pending_dialog_command_count','has_pending_dialog_commands','has_resolved_dialog_commands','bind_dialog_revision','has_pending_dialog_show','clear_dialog_flight','acknowledge_dialogs']:
        pos=body.index('fn '+name+'(')
        methods+=body[body.rindex('\n',0,pos):body.index('\n    }',pos)+6]+'\n'
    (work/'lifecycle.rs').write_text(P('oracle/lifecycle.rs').read_text().replace('// STATE',state).replace('// METHODS',methods))
    run('rustc','--edition=2021','-O','lifecycle.rs','-L','abi','-lstatic=routes')
    runs,refused,stale,consumed=map(int,run('./lifecycle').split())
    assert runs>=1000000
    stage['lifecycle']=dict(seed=1209,count=runs,refused=refused,stale=stale,consumed=consumed)

def live(stage):
    text=(rust/pkg/'src/covered.rs').read_text()
    stock=text[text.index('fn number('):text.index('/// The nodes of the entries')]
    adapter=P('oracle/adapter/held.rs').read_text()
    def expose(s):
        return s.replace('struct Covered(', 'struct Covered(pub(super) ').replace('    fn ','    pub(super) fn ').replace('fn number(', 'pub(super) fn number(')
    src=P('oracle/live.rs').read_text().replace('// STOCK',expose(stock)).replace('// ADAPTER',expose(adapter))
    start=text.index("fn covered<'a>")
    selector=P('oracle/standalone.rs').read_text()+text[start:text.index('\n}',start)+2]+'\n'+P('oracle/coverage.rs').read_text().split('#[cfg(not(bench))]')[0]
    (work/'live.rs').write_text(src.replace('// SELECTOR',selector))
    run('rustc','--edition=2021','-O','--cfg','test','live.rs','-L','abi','-lstatic=routes')
    counts=list(map(int,run('./live').split()))
    assert counts[0]>=1000000
    stage['selectors']=dict(seed=1209,count=counts.pop(0),covered_nodes=counts.pop(0))
    stage['live_cache']=dict(seed=1209,count=sum(counts[2:]),**dict(zip(['clear','forget','unavailable','refresh','hit'],counts)))
    assert sum(counts[2:])==1000000 and len(counts)==5

def compare(stage):
    live(stage)
    lifecycle(stage)
    dialog_edges(stage)
    import harvest
    (work/'keys.rs').write_text(P('oracle/keys.rs').read_text())
    run('rustc','--edition=2021','-O','keys.rs','-L','abi','-lstatic=routes')
    runs,accepted=map(int,run('./keys').split())
    assert runs>=1000000
    stage['navigation_keys']=dict(count=runs,seed=1209,accepted=accepted)
    assert oracle()==P('oracle/coverage.jsonl').read_text()
    harvest.harvest(rust,tree,stage)
    captured=harvest.captured(tree)
    assert captured==P('oracle/captured.json').read_text(), 'Rust capture changed, see portable.tsv and native.tsv'
    stage['observations']={name:sum(sum(vector.values()) for vector in cases.values()) for name,cases in json.loads(captured).items()}
    stage['distinct_inputs']=len(trace_cases.inputs())
    from integration import tests
    names={n.split('::')[-1] for samples in json.loads(captured).values() for n in samples}
    probes={'links_without_the_tabs_of_their_plan_are_refused':'tabs',
            'links_without_the_bar_of_their_plan_are_refused':'bar'}
    stage['captured_cases']={}
    for file,items in tests(rust):
        missing=[n for n in items if probes.get(n,n) not in names]
        assert not missing,missing
        stage['captured_cases'][file]=dict(total=len(items),product_probes=len(set(items)&probes.keys()))

def test_entry(data,file):
    # The archived Update 6 compiler predates per-entry reports.
    if 'test_report_version' not in data:
        assert 'entries' not in data
        return
    assert data['test_report_version']==2 and data['entry_errors']==0
    entry,=data['entries']
    assert P(entry['path']).name==file and entry['status']=='complete'
    names=[row['name'] for row in entry['tests']]
    assert len(set(names))==len(names)==data['passed']+data['failed'] and names
    assert sum(t['status']=='passed' for t in entry['tests'])==data['passed']
    assert sum(t['status']=='failed' for t in entry['tests'])==data['failed']

def suite_tests(stage):
    suite=work/'suite.lsrk'
    text=source()+replay()
    suite.write_text(text)
    result=run(laser,'test',suite,'--json')
    tests=stage['tests']=json.loads(result)
    assert tests['ok'] and tests['passed']==text.count('pub fn test_ce_') and len(tests['arms'])==3
    test_entry(tests,suite.name)
    print(result[:650],flush=True)
    stage['coverage_vectors']=len(P('oracle/coverage.jsonl').read_text().splitlines())
    if mode=='mutant': return
    run(laser,'build',suite,'--lean','--release','--target=wasm32','-o',work/'suite.wasm')
    stage['wasm_passed']=int(run('node',P('oracle/wasm.js').resolve(),work/'suite.wasm'))
    assert tests['passed']==stage['wasm_passed']

def refuse(stage):
    import verify_mutations
    stage['sweeps']=verify_mutations.results()
    stage['sweep_command']='./oracle/mutations.sh '+' '.join(P(f).stem for f in stage['sweeps'])
    stage['refused']={}
    trials=list(verify_mutations.verify(source()))
    provider=(work/'packet_tests.lsrk').read_text()
    assert provider.count('if parent!=0:')==1
    trials.append(('packet.lsrk',provider.replace('if parent!=0:', 'if false:')))
    assert provider.count('let name=loc_reason(edit a: workspace, code:)')==1
    trials.append(('spelling.lsrk',provider.replace('let name=loc_reason(edit a: workspace, code:)', 'let name=loc_reason(edit a: workspace, code: 2)')))
    for file,changed in trials:
        trial=work/('fault_'+file)
        trial.write_text(changed if file in ('packet.lsrk','spelling.lsrk') else changed+replay())
        name='laser test '+trial.name+' --json'
        print('Checking',name,flush=True)
        p=subprocess.run([laser,'test',trial,'--json'],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        data=json.loads(p.stdout)
        assert p.returncode and data['failed'] and not data['ok'] and not data['fuel_exhausted'],p.stdout[-800:]
        test_entry(data,trial.name)
        stage['refused'][file]=dict(command=name,failed=data['failed'])
        if file in ('audit_m1.lsrk','audit_m6.lsrk'):
            case='test_ce_routes_group_saturation' if file=='audit_m1.lsrk' else 'test_ce_routes_detail_is_outlet'
            failed=[t['name'] for t in data['entries'][0]['tests'] if t['status']=='failed']
            assert case in failed,failed
            stage['refused'][file]['tests']=failed

def provider_tests():
    suite=work/'packet_tests.lsrk'
    suite.write_text(providers.bundle()+P('oracle/packet_cases.lsrk').read_text().expandtabs(2)+P('oracle/spelling_cases.lsrk').read_text().expandtabs(2))
    results=json.loads(run(laser,'test',suite,'--json'))
    assert results['ok'] and results['passed'] and len(results['arms'])==3
    test_entry(results,suite.name)
    run(laser,'build',suite,'--lean','--release','--target=wasm32','-o',work/'packet_tests.wasm')
    results['wasm_passed']=int(run('node',P('oracle/wasm.js').resolve(),work/'packet_tests.wasm'))
    assert results['wasm_passed']==results['passed']
    return results

def main():
    global stage
    report['rustc']=run('rustc','--version').strip()
    report['laser']=run(laser,'--version').strip()
    assert report['compiler'] in report['laser'] and report['rustc'].startswith('rustc 1.100.1 ')
    if mode=='refresh':
        import harvest
        harvest.harvest(rust,tree,{})
        P('oracle/captured.json').write_text(harvest.captured(tree))
        P('oracle/coverage.jsonl').write_text(oracle())
        return
    if mode=='mutant':
        suite_tests({})
        return
    assert mode in ('k','check','bench')
    providers.verify()
    build()
    if mode=='bench':
        print(oracle(True))
        return
    providers.compile_route(run,laser,work,abi)
    providers.location(run,laser,work,abi)
    stage['provider_sha256']=hashlib.sha256(providers.bundle().encode()).hexdigest()
    report['verified_rung']=1
    stage=report['rungs'][2]={}
    suite_tests(stage)
    stage['provider_tests']=provider_tests()
    if mode=='k': return
    import csv,integration
    for row in csv.DictReader(P('coverage.csv').open()):
        assert (rust/row['rust_path']).read_bytes().count(b'\n')==int(row['rust_lines'])
    # The independent K fault trials use separate source names and no
    # Cargo processes. Overlap them with the stock comparisons.
    from concurrent.futures import ThreadPoolExecutor
    with ThreadPoolExecutor(max_workers=1) as pool:
        faults=pool.submit(refuse,stage)
        compare(stage)
        faults.result()
    import campaign
    stage['campaign']=campaign.compare()
    (work/'packet_probe.rs').write_text(P('oracle/packet_probe.rs').read_text())
    run('rustc','--edition=2021','packet_probe.rs','-L','abi','-lstatic=provider')
    run('./packet_probe')
    (work/'reader.rs').write_text(P('oracle/reader.rs').read_text())
    run('rustc','--edition=2021','-O','reader.rs','-L','abi','-lstatic=routes')
    keys,positions=map(int,run('./reader').split())
    assert keys>=1000000
    stage['reader']=dict(keys=keys,positions=positions)
    assert stage['reader']['positions']==2295
    (work/'book.rs').write_text(P('oracle/book.rs').read_text())
    run('rustc','--edition=2021','-O','book.rs','-L','abi','-lstatic=routes')
    run('./book')
    report['verified_rung']=2
    stage=report['rungs'][3]={}
    integration.integration(rust,tree,abi,stage)
    report['passed']=stage['passed']
    if stage['passed']: report['verified_rung']=3
    else: print('Rung 2 passed. Stock and adapted contract builds both failed with E0063.')

if __name__=='__main__':
    try: main()
    except Exception as exc:
        report['error']=str(exc)
        raise
    finally:
        if mode=='check':
            data=json.dumps(report,indent=2).replace(str(P.cwd()),'.').replace(str(work),'$WORK').replace(str(rust),'$RUST_TREE')
            P('evidence.json').write_text(data+'\n')
