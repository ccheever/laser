import os,re,shutil,json,sys,subprocess,hashlib
from pathlib import Path
from adapter.install import install, restore, ENTRIES

CARGO=['--offline','--locked','--config','profile.dev.package."*".opt-level=0']
FLAGS='--cfg exact_native --cfg exact_typography --cfg exact_canvas_draw'

def setup(rust,work):
    tree=work/'reference'
    if not (rust/'apple/tool/src/selection.rs').is_file():
        raise ValueError('Set RUST_TREE to the pinned Exact3 checkout')
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    restore(rust,tree)
    for line in Path('coverage.csv').read_text().splitlines()[1:]:
        filename=line.split(',')[0]
        assert (tree/filename).read_bytes()==(rust/filename).read_bytes(),filename
    env=dict(os.environ,RUSTFLAGS=FLAGS,CARGO_NET_OFFLINE='true',CARGO_PROFILE_DEV_DEBUG='0',
             CARGO_PROFILE_TEST_DEBUG='0',CLANG_MODULE_CACHE_PATH=str(work/'swift-cache'),
             SWIFT_MODULECACHE_PATH=str(work/'swift-cache'))
    for key in ('EXACT_TEST_BOOTED_SIMULATOR','EXACT_HOURLY_PRODUCTS','EXACT_HOURLY_SHARED_PRODUCTS','LISTS_TRACE','LISTS_BYPASS'):
        env.pop(key,None)
    return tree,env

def cargo_reference(rust,tree,env,run):
    from helpers import helpers
    example=tree/'apple/tool/examples/lists_reference.rs'
    example.parent.mkdir(exist_ok=True)
    code=helpers(rust)
    example.write_text(code)
    cmd=['cargo','run',*CARGO,'-p','exact-apple-tool','--example','lists_reference']
    raw=run(cmd,cwd=tree,env=env)
    return ''.join(line+'\n' for line in raw.splitlines() if line.startswith('["')),cmd

def engine_capture(tree,env,run):
    # A separate contract-only plan. Both original runs retain the manifest failure.
    from adapter.compile import contract_experiment
    tests=tree/'apple/tool/tests'
    src=contract_experiment((tests/'nested_paging/engine.rs').read_text())
    src=src.replace('        Metrics {','''        println!("LISTS {}",serde_json::json!(["width",text,size.to_bits(),width.to_bits(),
            (0.0f32.min(-0.0)).is_sign_negative(),(text.len() as f32 * size * 0.5).min(width).to_bits()]));
        Metrics {''',1)
    src=src.replace('        if retained == rebuilt {','''        println!("LISTS {}",serde_json::json!(["chrome",retained,rebuilt,retained==rebuilt,null]));
        if retained == rebuilt {''')
    src='use exact_apple_tool::root;\nmod engine {\n'+src+'\n}\n'
    (tests/'lists_engine.rs').write_text(src)
    cmd=['cargo','test',*CARGO,'-p','exact-apple-tool','--test','lists_engine','--','--nocapture']
    result=run(cmd,cwd=tree,env=env)
    data=[json.loads(row.split('LISTS ',1)[1]) for row in result.splitlines() if 'LISTS ' in row]
    assert '1 passed' in result and [r[3] for r in data if r[0]=='chrome']==[True,False], result[-1200:]
    return data,cmd

def test(work,tree,env,package,tests,label,bypass=None):
    path=work/(label+'.trace')
    path.unlink(missing_ok=True)
    e=dict(env,LISTS_TRACE=str(path))
    if bypass: e['LISTS_BYPASS']=bypass
    cmd=['cargo','test',*CARGO,'-p',package,'--no-fail-fast']
    for name in tests: cmd.extend(['--test',name])
    cmd.extend(['--','--test-threads=1'])
    if bypass: cmd.extend(['--exact','the_fixture_selects_uikit_scroll_reports'])
    print(label,cmd,flush=True)
    p=subprocess.run(cmd,cwd=tree,env=e,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    log=p.stdout
    (work/(label+'.log')).write_text(log)
    counts=re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;',log)
    names=re.findall(r'^test (\S+) \.\.\. (\w+)',log,re.M)
    hits=path.read_text().splitlines() if path.exists() else []
    record=dict(label=label,command=cmd,status=p.returncode,
                totals=dict(zip(['passed','failed','ignored'],[sum(int(r[i]) for r in counts) for i in range(3)])),
                cases=names,calls={key:hits.count(key) for key in ENTRIES})
    if p.returncode:
        record['output']=log[log.find('failures:') if 'failures:' in log else -3000:].replace(str(tree.resolve()),'$REFERENCE').replace(str(tree),'$REFERENCE').replace(str(work),'$WORK')
        print(record['output'][-900:],flush=True)
    print(label,record['totals'],record['calls'],flush=True)
    return record

def linked(rust,work,tree,env,laser,native,run):
    paths=[Path('../selection')/f for f in ['queries.lsrk','properties.lsrk']]
    src='\n'.join(p.read_text() for p in paths)
    (work/'selection_link.lsrk').write_text(src)
    cmd=[laser,'build','selection_link.lsrk','--release','--lean','--static-lib','libselection_link.a','--emit-abi','linkabi']
    output=run(cmd,env=native)
    results=dict(build=['laser',*cmd[1:]],source=hashlib.sha256(src.encode()).hexdigest(),
                 lean=re.findall(r'(\d+)/(\d+) CheckIr sites approved',output),checks=[],claimed=False)
    tool=('exact-apple-tool',['list','nested_paging'])
    dependent=('exact-macos',['select'])
    suites=[(tool,'tool'),(dependent,'macos')]
    if sys.platform=='darwin':
        suites.append((('exact-apple-tool',['pull_to_refresh']),'refresh'))
    results['skipped']=['s1_fold_host requires simulator ownership','ignored device and loopback cases']
    if sys.platform!='darwin': results['skipped'].append('Apple SDK compile probes')
    env['LISTS_ARCHIVE']=str(work)
    rows=results['checks']
    try:
        for phase in ('stock','linked'):
            if phase=='linked': install(rust,tree,work)
            for (pkg,tests),name in suites:
                rows.append(test(work,tree,env,pkg,tests,phase+'_'+name))
                Path('integration.json').write_text(json.dumps(results,indent=2)+'\n')
        for key in ENTRIES:
            rows.append(test(work,tree,env,tool[0],['nested_paging'],'bypass_'+key,key))
    finally:
        restore(rust,tree)
    checks={r['label']:r for r in rows}
    def parity(name):
        a,b=[checks[phase+'_'+name] for phase in ('stock','linked')]
        return a['status']==b['status'] and a['cases']==b['cases'] and a['totals']==b['totals'] and a['totals']['passed']+a['totals']['failed']>0
    results['parity']=all(parity(name) for _,name in suites)
    results['bypass_refused']=[key for key in ENTRIES if checks['bypass_'+key]['status']==0 and checks['bypass_'+key]['totals']['passed']==1 and
        checks['bypass_'+key]['calls'][key]==0 and checks['linked_tool']['calls'][key]>0 and
        all(checks['bypass_'+key]['calls'][other]>0 for other in ENTRIES if other!=key)]
    results['observed']=checks['linked_macos']['calls']['navigation_chrome']>0 and len(results['bypass_refused'])==len(ENTRIES)
    Path('integration.json').write_text(json.dumps(results,indent=2)+'\n')
    return results

def require_success(results):
    failures=[row['label'] for row in results['checks'] if row['status']]
    if not results['observed']: failures.append('K call tracing')
    if not results['parity']: failures.append('stock and linked parity')
    if failures:
        raise SystemExit('Integration failed: '+', '.join(failures)+'. See integration.json.')
