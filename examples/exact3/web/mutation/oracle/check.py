"""Stage shared declarations and test only this group's production K."""
from mutants import plan_view
import vectors, suites, frames, combine
import json, os, platform, re, shlex, shutil, subprocess, sys
from pathlib import Path

env = os.environ
work = Path(env['TMPDIR'])
laser = env['LASER']
mode = sys.argv[1] if len(sys.argv)>1 else 'check'
relative=mode=='differential'
if relative:mode='check'
report = dict(host=platform.platform(), compiler_pin=env['K_PIN'], rust_pin=env['EXACT3_PIN'])
commands = report['commands'] = []

def run(*args, reject=False):
    label = shlex.join(list(map(str,args)))
    for key in ['LASER','TMPDIR','RUST_TREE','CARGO_TARGET_DIR','HOME']:
        if env.get(key):
            label = label.replace(env[key],'$'+key)
    print(label,flush=True)
    commands.append(label)
    proc = subprocess.run(args,capture_output=True,text=True)
    if (proc.returncode!=0)!=reject:
        raise RuntimeError(proc.stdout[-2200:]+proc.stderr[-2200:])
    if reject and not proc.stdout: raise RuntimeError(proc.stderr[-1200:])
    return proc.stdout

def item(file,name):
    src = (Path(env['RUST_TREE'])/'web/src'/(file+'.rs')).read_text()
    start = src.rindex('\n',0,src.index('fn '+name+'('))+1
    return src[start:src.index('\n}',start)+2]+'\n'

def harvest():
    stock = ''.join(item('mutation_gates',name) for name in ['resource_gate','keyed_gate'])
    (work/'stock.rs').write_text(stock)
    shutil.copy('oracle/harvest.rs',work)
    run('rustc','--edition=2021','-O',work/'harvest.rs','-o',work/'harvest')
    rows = run(work/'harvest')
    path = Path('oracle/vectors.tsv')
    if mode=='harvest': path.write_text(rows)
    assert rows==path.read_text()
    report['oracle_rows']=len(rows.splitlines())

def lit(s):
    return 'b"'+''.join(chr(b) if 32<=b<=126 and b not in (34,92) else '\\x%02x'%b for b in s.encode())+'"'

def tests():
    result = []
    for i,line in enumerate(Path('oracle/vectors.tsv').read_text().splitlines()):
        k,n,g,m,s,w = line.split('\t')
        call = f'web_mutation_gate(keyed: {k}, count: {n}, gate: {lit(g)}, mounted: {lit(m)}, stand: {lit(s)}, edit dst: buf.as_mut_slice()'
        size = len(w.encode())
        result.append(f'''pub fn test_web_mutation_gate_{i}() -> bool:
\tfacets no_gc, fuel
\tvar buf: FixedArray[u8, {size}]=fixed_new()
\tif {call}.take_mut({size-1}))!=-1: return false
\tif {call})!={size}: return false
\treturn buf.as_slice().eq_at(0, {lit(w)})
''')
    return '\n'.join(result)+Path('oracle/boundaries.lsrk').read_text()

def stage():
    shutil.copy('../types.lsrk',work)
    latest = max(Path('../../base/snapshot').glob('[0-9]*'))
    for p in Path('vendor/base').glob('*/*.lsrk'):
        assert p.read_bytes()==(latest/p.name).read_bytes()
        print(p.name,'matches snapshot',latest.name)
        shutil.copy(p,work)
    path = work/'webmutation.lsrk'
    files=[Path(f) for f in (Path('order').read_text()+Path('oracle/saves/order').read_text()).splitlines()]
    for f in files:
        if f.parts[0]=='vendor' and f.parts[1] in ('routing','draw'):
            assert f.read_bytes()==(Path('..')/f.relative_to('vendor')).read_bytes()
        if f.parts[:2]==('vendor','plan'): assert f.read_bytes()==(Path('../..')/f.relative_to('vendor')).read_bytes()
    unit='\n'.join(p.read_text() for p in files)
    unit=plan_view(unit,work)
    unit='from "types.lsrk" import WebTransport, WebSpan\n'+unit
    unit=re.sub(r'(?m)^(?:  )+',lambda m:'\t'*(len(m[0])//2),unit)
    sanitize=Path('../sanitize/sanitize.lsrk').read_text()
    # Link the unchanged functions used from sources, including its span
    # splice. The web join takes these directly from the owning group.
    append=Path('../sources/append.lsrk').read_text()
    gates=Path('../sources/gates.lsrk').read_text()
    helpers=append[append.index('fn web_sources_put'):append.index('fn web_sources_number')]
    helpers+=append[append.index('fn web_sources_valid'):append.index('fn web_sources_section')]
    helpers+=gates[gates.index('pub fn web_sources_request_mount'):gates.index('pub fn web_sources_scalar_gate_rows')]
    active=Path('../active/walk.lsrk').read_text()
    helpers+=active[active.index('@export_abi\npub fn web_active_resource_inputs'):active.index('// Mode 0 publishes')]
    path.write_text(unit+'\n'+sanitize[sanitize.index('fn web_sanitize_append'):sanitize.index('@export_abi\npub fn web_escape_inline_style')]+helpers)
    return path

def replay(source,extra=""):
    path = work/'replay.lsrk'
    cases = tests()+"\n"+extra
    path.write_text(source+'\n'+cases)
    import test_report
    data=json.loads(run(laser,'test',path,'--json','--pilot-fuel','200000000','--native-timeout-ms','3600000'))
    test_report.complete(data,path)
    print({k:v for k,v in data.items() if k!='entries'},flush=True)
    assert data['ok'] and data['passed']==cases.count('pub fn test_')
    assert data['arms']==['native-o3','native-asan-ubsan','pilot']
    report['replay']=json.loads(json.dumps(data).replace(str(work),'$TMPDIR'))

def build(path):
    # Keep the record module separate for both release targets. FixedArray
    # fixtures need local declarations, so only replay uses the local copy.
    rows=Path('code/mutation_rows.lsrk')
    directory=work/'release'
    directory.mkdir(exist_ok=True)
    plan_view('',directory)
    shutil.copy(rows,directory)
    shutil.copy('../types.lsrk',directory)
    names=re.findall(r'(?m)^pub record (\w+):',rows.read_text())
    imports='from "mutation_rows.lsrk" import '+', '.join(names)+'\n'
    source=path.read_text()
    assert source.count(rows.read_text())==1
    path=directory/path.name
    source=source.replace(rows.read_text(),'')
    saved=Path('oracle/saves/rows.lsrk')
    shutil.copy(saved,directory)
    source=source.replace(saved.read_text(),'')
    names=re.findall(r'(?m)^pub record (\w+):',saved.read_text())
    imports+='from "rows.lsrk" import '+', '.join(names)+'\n'
    path.write_text(imports+source)
    for target in ['native64','wasm32']:
        args=['--emit-abi',work,'--static-lib',work/'libwebmutation.a'] if target=='native64' else ['--target=wasm32','-o',work/'webmutation.wasm']
        log=run(laser,'build',path,'--release','--lean',*args)
        a,t=map(int,re.search(r'(?:LEAN |^  )(\d+)/(\d+)',log,re.M).groups())
        report[target]=dict(approved=a,residual=t-a)
        print(target,report[target],flush=True)

def first_request():
    (work/'local_request_rows.rs').write_text(item('mutation_host','local_request_rows'))
    shutil.copy('oracle/first_request.rs',work)
    env['BINDINGS']=str(work/'webmutation.rs')
    run('rustc','--edition=2021','-O',work/'first_request.rs','-L',work,'-lstatic=webmutation','-o',work/'first_request')
    ok,refused=map(int,run(work/'first_request').split())
    assert min(ok,refused)>0 and ok+refused==1000000
    return dict(ok=ok,refused=refused)

def bench():
    import resource,statistics
    shutil.copy('oracle/compare.rs',work)
    env['BINDINGS']=str(work/'webmutation.rs')
    run('rustc','--edition=2021','-O',work/'compare.rs','-L',work,'-lstatic=webmutation','-o',work/'compare')
    # Isolate RSS for each language with an otherwise identical executable.
    report['peak_rss']={}
    for side in ['rust','k']:
        commands.append('$TMPDIR/compare '+side)
        proc=subprocess.Popen([work/'compare',side])
        _,status,usage=os.wait4(proc.pid,0)
        proc.returncode=os.waitstatus_to_exitcode(status)
        assert proc.returncode==0
        report['peak_rss'][side]=usage.ru_maxrss
    pairs = run(work/'compare')
    print('rust_ns k_ns control_ns rust_capacity k_capacity',flush=True)
    print(pairs)
    report['workload']='100000 resource and keyed gate strings'
    report['pairs']=[list(map(int,row.split())) for row in pairs.splitlines()]
    ratios=[k/r for r,k,*_ in report['pairs']]
    report['k_over_rust']=dict(median=statistics.median(ratios),minimum=min(ratios),maximum=max(ratios))
    Path('baseline.json').write_text(json.dumps(report,indent=2)+'\n')

def successful(results):
    assert len(results)==2 and all(not r['exit'] and r['passed'] for r in results.values())

def main():
    import matrix,mutants,faults,summary,compare_suites
    import scenarios,mount,wire
    path=stage()
    source=path.read_text()
    extra=vectors.tests(vectors.load()+vectors.matrix_rows(),lit)+'\n'+frames.tests(lit)+'\n'+scenarios.tests(lit)+'\n'+mount.tests(lit)+"\n"+wire.tests(lit)
    base_cases=tests()+'\n'+extra
    regressions=sorted(Path('oracle/regressions').glob('*.lsrk'))
    for path_regression in regressions:
        extra+='\n'+path_regression.read_text()
    cases=tests()+'\n'+extra
    if mode=='substitution':
        import substitution
        build(path)
        substitution.check(work,run)
        return
    if mode=='mutate':
        mutants.audit(source,cases,int(sys.argv[2]) if len(sys.argv)>2 else 5)
        return
    if mode=='negative':
        print(faults.reject(source,cases,work,run,laser))
        return
    if mode in ('replay','k'):
        replay(source,extra)
        if mode=='k': build(path)
        return
    if mode in ('capture','fixtures'):
        if mode=='capture': successful(suites.suites(work,True,run))
        print(vectors.harvest(work,True))
        return
    if mode in ('integration','full'):
        results=suites.suites(work,False,run,mode=='full')
        if mode=='full': compare_suites.contrast(work)
        successful(results)
        return
    assert mode in ('check','resume','focused','bench','matrix','harvest')
    report['rustc']=run('rustc','--version').strip()
    harvest()
    report['frame_rows']=frames.harvest(work,run,mode=='harvest')
    report['mount']=mount.harvest(work,item,run,mode=='harvest')
    if mode=='harvest': return
    if mode=='bench':
        build(path)
        bench()
        return
    if mode in ('check','focused','resume'):
        report['reference']=suites.suites(work,True,run)
        successful(report['reference'])
    if mode!='matrix':
        report['observed']=vectors.harvest(work,False)
        replay(source,extra)
    build(path)
    rows=matrix.prepare(work,item,run)
    assert rows==vectors.matrix_rows()
    report['boundary_rows']=len(rows)
    report['random_native']=matrix.compare(work,run)
    report['generated_wire']=wire.generated(work,item,run)
    report['first_request']=first_request()
    report['generated_mount']=mount.generated(work,run)
    report['generated_scripts']=frames.generated(work,run)
    if mode=='matrix': return
    import table_cases,defaults
    report["style_defaults"]=defaults.check(work,run)
    report['generated_tables']=table_cases.generated(work,item,run)
    report['wasm_rows']=int(run('node','oracle/wasm.mjs',work/'webmutation.wasm'))
    assert report['wasm_rows']==len(vectors.load())+len(rows)
    report['faults']=faults.reject(source,cases,work,run,laser)
    folder=work
    report['focused']=suites.suites(work,False,run)
    successful(report['focused'])
    report['linked_calls']=summary.calls(folder)
    import call_audit
    report['bypass']=call_audit.bypass(folder)
    report['save_vectors']=scenarios.fixtures(work,run)
    report['scenarios']=scenarios.audit(folder)
    if mode=='focused':
        import substitution
        report['substitutions']=substitution.check(work,run)
        return
    if mode in ('check','resume'):
        import resume
        stamp=resume.fingerprint(source,cases,['../types.lsrk','../shared/plan_view.lsrk','order','oracle/saves/order','oracle/mutants.py'])
        stamp.update(limit=5)
        root=work/'audit'
        reused=resume.verify(root,stamp)
        rerun=[]
        if not reused and regressions:
            prior=dict(stamp,cases=resume.digest(base_cases.encode()))
            if resume.verify(root,prior):
                (root/'source_logs.json').unlink(missing_ok=True)
                rerun=[p.stem for p in regressions]
                env['AUDIT_ONLY']=','.join(rerun)
                results=mutants.audit(source,cases,5)
                assert set(results)=={p.name for p in regressions}
                del env['AUDIT_ONLY']
                resume.seal(root,stamp)
                reused=True
        if not reused:
            if mode=='resume' and env.get('MUTATION_REQUIRE_SAMPLE'):
                raise RuntimeError('Current inputs do not match the selected mutation results')
            (root/'source_logs.json').unlink(missing_ok=True)
            mutants.audit(source,cases,5)
        audit_pin=json.loads((root/'stamp.json').read_text())['inputs']['k']
        report['mutation_inputs']=dict(reused=reused,extra_sweeps=rerun,pin=audit_pin,inputs=stamp)
        if reused and (root/'source_logs.json').exists():
            report['mutation_inputs']['samples']=json.loads((root/'source_logs.json').read_text())
        (work/'dep-retry.log').unlink(missing_ok=True)
        suites.suites(work,False,run,True,prepared=True)
        report["mode_repeats"]=suites.mode_repeats(work)
        suites.hourly(work)
        compare_suites.contrast(work)
        suites.hourly(work,True)
        import history_results
        report['stock_histories']=history_results.stock(work,mode=='resume')
        report['equal_histories']=report['stock_histories']['reports']==report['scenarios']['reports']
    # Keep replacement binaries away from the primary Cargo comparisons.
    import substitution
    report['substitutions']=substitution.check(work,run)
    (work/'before-join.json').write_text(json.dumps(report,indent=2)+'\n')
    finish(folder)

def distinguish_archives(report):
    # Carry previous observations separately. They are not Update 7 tests.
    metadata=report['mutation_inputs'].get('samples',{})
    current=report['sample']['files']
    historical={p:current.pop(p) for p,entry in metadata.items() if entry['pin']!=report['compiler_pin']}
    if historical:report['sample']['archived_files']=historical

def finish(folder):
    import summary
    report['sample']=summary.sample(work)
    distinguish_archives(report)
    report['joins']=combine.check(work)
    report['integration']=summary.suite_log(work,folder)
    report['hourly']=summary.hourly(folder,work)
    with Path('oracle/integration-output.txt').open('a') as notes:
        for label in ['linked','stock']:
            notes.write('\n'+label+' history audit\n'+(work/(label+'-history-summary.txt')).read_text())
    hourly=report['hourly']
    report['hourly_observed']=bool(hourly['adapter']['calls'] and not hourly['rust']['calls']
        and hourly['adapter']['batches'] and hourly['rust']['batches'])
    report['rung3']=False
    report['ownership_gap']='Borrowed plan and census state, projection and edit publication still need sibling owners.'
    report['suites_passed']=all(not r['exit'] and r['passed'] for r in report['integration']['linked'].values())
    import differential
    report['differential']=differential.contrast(report)
    Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
    if not report['hourly_observed']:sys.exit('Missing linked or stock hourly observations')
    if not report['differential']['passed']:sys.exit('Stock comparison failed. See evidence.json')
    if relative:return
    if (not report['suites_passed'] or any(hourly[side]['exit'] for side in ('adapter','rust'))
        or report['stock_histories']['exit'] or report['scenarios']['exit'] or not report['equal_histories']):
        sys.exit('Integrated suites failed. See oracle/integration-output.txt and evidence.json')
    if any(r['exit'] for r in report['joins']): sys.exit('Sibling join failed. See evidence.json')
if __name__=='__main__':main()
