import os,re,sys,shutil,subprocess,json,platform,hashlib,collections,shlex
from pathlib import Path as P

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
    assert 'DRAW_TRACE' in observed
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
    wrapper=source[source.index('pub(crate) const WRAPPER'):source.index('const STYLE')]
    (src/'drawing.rs').write_text(wrapper+P('oracle/adapter/drawing.rs').read_text()+tests)
    (src/'drawing_module.rs').unlink(missing_ok=True)
    shutil.copy('oracle/adapter/layout.rs',src/'drawing_layout.rs')
    shutil.copy('oracle/adapter/wire.rs',src/'draw_wire.rs')

def integrate(work,stage,run,clean):
    tree=work/'linked'
    prepare(work,tree,run)
    env=dict(os.environ,DRAW_LIB=str(work),RUST_TEST_THREADS='2',
             NODE_OPTIONS='--require="'+str(P('oracle/tempdir.cjs').resolve())+'"')
    stage['binding_sha256']=hashlib.sha256((work/'webdraw.rs').read_bytes()).hexdigest()
    prefix=[sys.executable,'-B',str(P('oracle/offline.py').resolve())] if platform.system()=='Linux' else []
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
    focused=['--lib','--test','caltrain-home','--test','commit-window-drawing','--',
             'drawing_regressions::','drawing::hooks::','publish_pixel_drawer','publish_commit_window_drawing',
             'typed_map_body_matches_the_native_door','--include-ignored']
    trace=work/'trace.tsv'
    data=suite('draw','exact-static-web',focused,DRAW_TRACE=str(trace),
               EXACT_CALTRAIN_SITE=str(work/'caltrain'),EXACT_COMMIT_WINDOWS_DRAWING=str(work/'window'))
    if trace.exists():
        calls=collections.defaultdict(collections.Counter)
        for line in trace.read_text().splitlines():
            case,entry=line.split('\t')
            calls[case][entry]+=1
        stage['observed']=dict(sorted(calls.items()))
    if stats['draw']['exit'] or stats['draw']['passed']!=21 or not stage.get('observed'):
        raise RuntimeError(data[-1800:])
    suite('dependent','exact-web-bake',[])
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
