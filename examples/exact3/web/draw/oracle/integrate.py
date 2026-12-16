import os,re,sys,shutil,subprocess,json,platform,hashlib,collections,shlex
from pathlib import Path as P

def binding_digest(data):
    # The generator's header includes the current Git revision and build
    # path. Hash the complete Rust body, including all emitted attributes.
    while data.startswith(b'//'):
        data = data.partition(b'\n')[2]
    assert data.startswith(b'#[')
    return hashlib.sha256(data).hexdigest()

def offline():
    return [sys.executable,'-B',str(P('oracle/offline.py').resolve())] if platform.system()=='Linux' else []

def focus():
    return ['--lib','--test','caltrain-home','--test','commit-window-drawing','--',
             'drawing_regressions::','seeded_drawing_hooks_refuse_a_missing_or_duplicate_anchor','publish_pixel_drawer','publish_commit_window_drawing',
             'typed_map_body_matches_the_native_door','--include-ignored']

def prepare(work,tree,run):
    web=tree/'web'
    src=web/'src'
    rust=P(os.environ['RUST_TREE'])
    orig=rust/'web/src'
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    lib=(orig/'lib.rs').read_text()
    (src/'lib.rs').write_text(lib.replace('mod drawing;', 'extern crate draw_ffi;\nmod drawing;'))
    # Record only completed calls in the dedicated tracing run.
    source=(work/'webdraw.rs').read_text()
    def trace(m):
        return m[1]+f'''if let Some(log)=std::env::var_os("DRAW_TRACE"){{
        use std::io::Write;
        let mut f=std::fs::OpenOptions::new().append(true).create(true).open(log).unwrap();
        let row=format!("{{}}\\t{m[2]}\\n",std::thread::current().name().unwrap_or("-"));
        f.write_all(row.as_bytes()).unwrap();
    }}
    Ok(out_ret)'''
    observed=re.sub(r'(pub fn (web_\w+)\([^{{]+?\{.*?LaserError::from_status\(st\)\?;\s*)Ok\(out_ret\)',trace,source,flags=re.S)
    def skip(m):
        return m[0]+f"""
    if std::env::var("DRAW_SKIP").as_deref()==Ok("{m[1]}") {{
        eprintln!("DRAW_SKIP {m[1]}");
        return Err(LaserError::ContractViolation);
    }}
"""
    observed=re.sub(r'pub fn (web_\w+)\([^{]+?\{',skip,observed)
    assert 'DRAW_TRACE' in observed and 'DRAW_SKIP' in observed
    (work/'observed.rs').write_text(observed)
    run('rustc','--crate-name','draw_ffi','--edition=2021','-O','--crate-type=rlib',work/'observed.rs',
        '-L',f'native={work}','-l','static=webdraw','-o',work/'libdraw_ffi.rlib')
    build=(rust/'web/build.rs').read_text()
    (web/'build.rs').write_text(build.replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search={}", env!("DRAW_LIB"));
    println!("cargo:rerun-if-changed={}/libdraw_ffi.rlib", env!("DRAW_LIB"));'''))
    source=(orig/'drawing.rs').read_text()
    tests=source[source.index('const TURN_HOOKS'):source.index('pub(crate) fn turn')]+source[source.index('#[test]'):]
    tests='#[cfg(test)]\nmod hooks {\nuse super::turn;\n'+tests+'}\n'
    run('rustc','--edition=2021','-O','oracle/wrapper.rs','-L',work,'-lstatic=webdraw','-o',work/'wrapper')
    wrapper=run(work/'wrapper')
    assert wrapper==source[source.index('pub(crate) const WRAPPER'):source.index('const STYLE')]
    (src/'drawing.rs').write_text(wrapper+P('oracle/adapter/drawing.rs').read_text()+tests)
    (src/'drawing_module.rs').unlink(missing_ok=True)
    shutil.copy('oracle/adapter/layout.rs',src/'drawing_layout.rs')
    shutil.copy('oracle/adapter/wire.rs',src/'draw_wire.rs')
    shutil.copy(P(os.environ.get('DRAW_SHARED','../shared'))/'adapter/file_map.rs',src/'draw_files.rs')

def integrate(work,stage,run,clean,focused_only=False):
    tree=work/'linked'
    prepare(work,tree,run)
    env=dict(os.environ,DRAW_LIB=str(work),RUST_TEST_THREADS='2',
             NODE_OPTIONS='--require="'+str(P('oracle/tempdir.cjs').resolve())+'"')
    stage['binding_sha256']=binding_digest((work/'webdraw.rs').read_bytes())
    prefix=offline()
    root=P(env['CARGO_TARGET_DIR']).resolve()
    stats=stage['results']={}
    def suite(label,package,flags,**options):
        cmd=prefix+['cargo','test','--offline','--locked','--no-fail-fast','-p',package]+flags
        stage['commands'].append(clean(shlex.join(cmd)))
        print(label,flush=True)
        log=work/(label+'.log')
        with log.open('w') as stream:
            code=subprocess.run(cmd,cwd=tree,env=dict(env,**options),stdout=stream,stderr=subprocess.STDOUT).returncode
        data=log.read_text(errors='replace')
        totals=[0,0,0]
        for part in re.split(r'(?m)^ +(?:Running |Doc-tests )',data)[1:]:
            summaries=re.findall(r'(?m)^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',part)
            if summaries:
                totals=[a+int(b) for a,b in zip(totals,summaries[-1])]
        stats[label]=dict(exit=code,passed=totals[0],failed=totals[1],ignored=totals[2])
        print(stats[label],flush=True)
        if code:
            path=P('oracle/failures')/(label+'.txt')
            path.parent.mkdir(exist_ok=True)
            failed='\n'.join(part for part in re.split(r'(?m)(?=^ +Running )',data) if 'test result: FAILED' in part)
            detail=clean(failed or data)
            detail=re.sub(r'(?m)^test [^\n]+ \.\.\. (?:ok|ignored[^\n]*)\n','',detail)
            path.write_text('\n'.join(line.rstrip() for line in detail.splitlines()).strip()+'\n')
            stats[label]['output']=str(path)
        # Discard only the integration binaries just built in this scratch
        # target. A whole web suite can otherwise retain over 40 GiB.
        if label.startswith('tests-'):
            for binary in re.findall(r'(?m)^ +Running tests/.*? \((.+)\)$',data):
                item=P(binary).resolve()
                if root in item.parents and 'exact-static-web' in item.parts and item.is_file():
                    item.unlink()
        return data
    focused=focus()
    trace=work/'trace.tsv'
    trace.unlink(missing_ok=True)
    data=suite('draw','exact-static-web',focused,DRAW_TRACE=str(trace),
               EXACT_CALTRAIN_SITE=str(work/'caltrain'),EXACT_COMMIT_WINDOWS_DRAWING=str(work/'window'))
    if trace.exists():
        calls=collections.defaultdict(collections.Counter)
        for line in trace.read_text().splitlines():
            case,entry=line.split('\t')
            calls[case][entry]+=1
        stage['observed']=dict(sorted(calls.items()))
    if stats['draw']['exit'] or stats['draw']['passed']!=len(expected_cases())+1 or not stage.get('observed'):
        raise RuntimeError(data[-1800:])
    skipped_entries(data,tree,env,stage,clean)
    suite('dependent','exact-web-bake',[])
    if focused_only:
        stage['complete']=False
        return stats['dependent']['exit']==0 and stats['dependent']['passed']>0
    info=json.loads(run('cargo','metadata','--format-version=1','--no-deps','--offline','--locked',cwd=tree))
    web=next(p for p in info['packages'] if p['name']=='exact-static-web')
    targets=sorted(t['name'] for t in web['targets'] if t['kind']==['test'])
    stage['test_targets']=len(targets)
    suite('lib','exact-static-web',['--lib'])
    for i in range(0,len(targets),10):
        suite(f'tests-{i:03}','exact-static-web',[v for name in targets[i:i+10] for v in ['--test',name]])
    suite('doc','exact-static-web',['--doc'])
    stage['complete']=all(x['exit']==0 for x in stats.values()) and stats['dependent']['passed']>0
    stage['web_totals']={key:sum(row[key] for name,row in stats.items() if name not in ('dependent','draw'))
                         for key in ('passed','failed','ignored')}
    return stage['complete']

def expected_cases():
    tests=P(os.environ['RUST_TREE'])/'web/tests'
    names=set()
    for prefix,file in [('drawing_regressions::','caltrain-home/drawing_regressions.rs'),
                        ('','commit-window-drawing.rs')]:
        names.update(prefix+name for name in re.findall(
            r'(?m)^#\[test\]\n(?:#\[[^\n]*\]\n)*fn (\w+)\(', (tests/file).read_text()))
    names.add('drawing::hooks::seeded_drawing_hooks_refuse_a_missing_or_duplicate_anchor')
    assert any(n.startswith("drawing_regressions::") for n in names)
    return names

def verify_trace(stage):
    names=expected_cases()
    entries=set('web_draw_'+name for name in
                'admits any_surface can_share_data children codes enabled file manifest_names manifest_row module on_route path publish_input request runtime scope select_calls selected turn'.split())
    entries.update(('web_drawing_publish','web_layout_rust'))
    def check(calls):
        seen={entry for row in calls.values() for entry,count in row.items() if count}
        return all(any(calls.get(name,{}).values()) for name in names) and seen==entries
    calls=stage['observed']
    assert check(calls)
    for skip in entries:
        assert not check({case:{k:v for k,v in row.items() if k!=skip} for case,row in calls.items()})
    stage['trace_check']=dict(cases=len(names),entries=len(entries),missing_entry_traces_refused=len(entries))
    control=P('../oracle/failures/stock-exact-static-web.txt')
    if 'lib' in stage['results']:
        assert control.is_file(), 'missing stock web comparison'
        def failed(p):
            # Recover only the last summary of each Cargo target, excluding nested browser runs.
            names=set()
            for group in re.split(r'(?m)^ *Running ',p.read_text()):
                blocks=re.findall(r'(?ms)^failures:\n((?:    [^\n]+\n)+)\ntest result: FAILED',group)
                if blocks:
                    names.update(blocks[-1].split())
            return names
        baseline=failed(control)
        found=set()
        for label,row in stage['results'].items():
            if label in ('draw','dependent') or not row['exit']: continue
            current=failed(P(row['output']))
            assert current and row['failed'], f'{label} failed without a test failure summary'
            found.update(current)
        stage['comparison']=dict(reference=str(control),common=len(found&baseline),
                                 only_linked=sorted(found-baseline),only_stock=sorted(baseline-found))
        only_linked=stage['comparison']['only_linked']
        # The stock list is older than this run. Rerun each extra failure on
        # the unmodified tree (RUST_TREE, same offline runner): a test that
        # fails there too fails for a reason the adapter does not touch.
        targets={}
        for label,row in stage['results'].items():
            if label in ('draw','dependent') or not row['exit']: continue
            for group in re.split(r'(?m)^ *Running ',P(row['output']).read_text())[1:]:
                head=group.splitlines()[0]
                target=['--lib'] if head.startswith('unittests src/lib.rs') else (
                    ['--test',head.split()[0].removeprefix('tests/').removesuffix('.rs')] if head.startswith('tests/') else None)
                for name in re.findall(r'(?m)^test (\S+) \.\.\. FAILED$',group):
                    if target: targets[name]=target
        rerun=stage['comparison']['stock_rerun']={}
        for name in only_linked:
            if name not in targets: continue
            cmd=offline()+['cargo','test','--offline','--locked','-p','exact-static-web']+targets[name]+['--','--exact',name,'--include-ignored']
            p=subprocess.run(cmd,cwd=os.environ['RUST_TREE'],capture_output=True,text=True)
            out=P('oracle/failures')/f'stock-rerun-{name}.txt'
            out.write_text('\n'.join(line.rstrip() for line in (p.stdout+p.stderr).replace(os.environ['HOME'],'$HOME').splitlines()[-200:])+'\n')
            rerun[name]=dict(command=' '.join(cmd[len(offline()):]),stock='failed' if p.returncode and f'test {name} ... FAILED' in p.stdout else 'passed',output=str(out))
        only_linked=[n for n in only_linked if rerun.get(n,{}).get('stock')!='failed']
        assert only_linked == [], f'new failures in linked web tests: {only_linked}'

def skipped_entries(data,tree,env,stage,clean):
    """Run the same Rust case from its Cargo binary with one K call disabled."""
    binaries={}
    for part in re.split(r'(?m)^ +Running ',data)[1:]:
        path=re.search(r'^.* \((.+)\)$',part.splitlines()[0])
        if not path: continue
        binary=(tree/path[1]).resolve()
        for case in re.findall(r'(?m)^test (\S+) \.\.\. ok$', part):
            binaries[case]=binary
    expected=expected_cases()|{'typed_map_body_matches_the_native_door'}
    assert expected<=binaries.keys(), expected-binaries.keys()
    entries=collections.defaultdict(list)
    for case,counts in stage['observed'].items():
        if case in binaries:
            for name in counts:
                entries[name].append(case)
    results=stage['skip_trials']={}
    for name,cases in sorted(entries.items()):
        case=min(cases,key=lambda c:(c.startswith('publish'),sum(stage['observed'][c].values()),c))
        cmd=offline()+[str(binaries[case]),'--exact',case,'--include-ignored']
        options=dict(env,DRAW_SKIP=name,EXACT_CALTRAIN_SITE=str(tree.parent/('site-'+name)),
                     EXACT_COMMIT_WINDOWS_DRAWING=str(tree.parent/('window-'+name)))
        proc=subprocess.run(cmd,cwd=tree/'web',env=options,capture_output=True,text=True)
        log=proc.stdout+proc.stderr
        if not proc.returncode or 'DRAW_SKIP '+name not in log or f'test {case} ... FAILED' not in log:
            raise RuntimeError(f'{name} skip trial inconclusive: '+clean(log[-1400:]))
        results[name]=dict(case=case,command=clean(shlex.join(cmd)),exit=proc.returncode)
        print('skip rejected',name,case,flush=True)
    assert set(results)=={key for counts in stage['observed'].values() for key in counts}
