"""Exercise an isolated build of web and its route-check dependent."""
from pathlib import Path
import tempfile,hashlib,os, sys, re, json, subprocess, shlex, platform
from collections import Counter
from adapter.prepare import install

def integrate(work,stage,prepare=True,full=False,only_crate=False):
    rust=Path(os.environ['RUST_TREE']).resolve()
    tree=work/'linked'
    if prepare: install(tree,work,rust)
    trace=work/'observed.tsv'
    trace.write_text('')
    grouped=Path(tempfile.mkdtemp(prefix='groups-',dir=work))
    keyed=Path(tempfile.mkdtemp(prefix='keys-',dir=work))
    for path in [grouped,keyed]:path.mkdir(exist_ok=True)
    env=dict(os.environ,WINDOWS_LIB=str(work),WINDOWS_TRACE=str(trace),RUST_TEST_THREADS='2',
             EXACT_GROUPED_OUT=str(grouped),EXACT_GROUPED_SOURCE='http://127.0.0.1:8080',
             EXACT_KEYED_STACK_OUT=str(keyed),NODE_OPTIONS='--require='+str(Path('../oracle/tempdir.cjs').resolve()))
    runner=[]
    if platform.system()=='Linux':runner=['python3','-B','../oracle/offline.py']
    def test(name,options,package='exact-static-web'):
        cmd=runner+['cargo','test','--manifest-path',str(tree/'Cargo.toml'),'--offline','--locked','--no-fail-fast','-p',package]+options
        trace.write_text('')
        log=work/(name+'.log')
        with log.open('w') as fp:
            code=subprocess.run(cmd,env=env,stdout=fp,stderr=subprocess.STDOUT).returncode
        data=log.read_text(errors='replace')
        summary=re.findall(r'^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',data,re.M)
        stats={k:sum(map(int,v)) for k,v in zip(('passed','failed','ignored'),zip(*summary))}
        stats['exit']=code
        stats['summaries']=len(summary)
        stats['failed_tests']=sorted(re.findall(r'^test (.+) \.\.\. FAILED$',data,re.M))
        stage[name]=dict(stats,command=shlex.join(cmd).replace(str(work),'$TMPDIR'))
        rows=[line.rsplit('\t',1) for line in trace.read_text().splitlines()]
        calls=Counter(row[-1] for row in rows)
        if name in ('web','published','keyed'):
            stage[name]['by_case']={case:dict(Counter(row[-1] for row in rows if row[0]==case))
                for case in sorted(set(row[0] for row in rows))}
        stage[name]['observed']=dict(calls)
        print(name,stats,flush=True)
        if code:
            lines=data.splitlines()
            failures=[l for l in lines if 'FAILED' in l or l.startswith('error')]
            stage[name]['failures']=[l.replace(str(work),'$TMPDIR') for l in failures[:100]]
            report=re.sub(r'(?m)^test [^\n]+ \.\.\. (?:ok|ignored[^\n]*)\n','',data)
            report=report.replace(str(work),'$TMPDIR').replace(str(os.environ['CARGO_TARGET_DIR']),'$CARGO_TARGET_DIR')
            report=report.replace(str(Path.cwd().parent),'$WEB').replace(str(Path.home()),'$HOME')
            Path('oracle/failures/'+name+'.txt').write_text(report.rstrip()+'\n')
        if not summary and code: print(data[-700:],flush=True)
    if only_crate:
        stage.update(json.loads((work/'integration.json').read_text()))
        from batches import execute
        execute(work,tree,env,runner,stage)
        (work/'integration.json').write_text(json.dumps(stage,indent=2)+'\n')
        return
    test('web',['--lib','--test','events','--test','grouped_list','--test','height_drag','--test','keyed-stack','--','list_window::','reach::','height_drag','overdamped_height','grouped_list','visible_display','list_free_release'])
    # Exercise methods that the K selection code now calls internally.
    # No existing source test or test filter is changed.
    lib=tree/'web/src/lib.rs'
    lazy=tree/'web/src/list_window_lazy.rs'
    navigation=Path('oracle/lazy_dispatch.rs').resolve()
    source=lazy.read_text()
    original=lib.read_text()
    probe=Path('oracle/reach_dispatch.rs').resolve()
    try:
        lib.write_text(original+f'\n#[cfg(test)] #[path = "{probe}"] mod windows_checks;\n')
        lazy.write_text(source+f'\n#[cfg(test)] #[path = "{navigation}"] mod windows_checks;\n')
        test('admission',['--lib','--','--exact','windows_checks::reach_dispatch',
                          'list_window::lazy::windows_checks::compare_navigation'])
    finally:
        lib.write_text(original)
        lazy.write_text(source)
    from drag_publish import publish
    products,calls=publish(work,tree,env,runner,True)
    expected=json.loads(Path('oracle/drag_products.json').read_text())
    differences=sorted(k for k in set(products)|set(expected) if products.get(k)!=expected.get(k))
    stage['drag']=dict(matching_files=len(expected.keys()&products.keys())-sum(
        products[k]!=expected[k] for k in expected.keys()&products.keys()),
        differences=differences,observed=calls,exit=int(bool(differences)))
    test('published',['--test','grouped_list','--','--ignored'])
    if stage['published']['exit']==0:
        products={str(f.relative_to(grouped)):hashlib.sha256(f.read_bytes()).hexdigest() for f in grouped.rglob('*') if f.is_file()}
        expected=json.loads(Path('oracle/products.json').read_text())
        stage['published']['matching_files']=sum(products.get(k)==v for k,v in expected.items())
        stage['published']['differences']=sorted(k for k in set(products)|set(expected) if products.get(k)!=expected.get(k))
    test('keyed',['--test','keyed-stack','--','--ignored'])
    test('painted',[],'exact-painted')
    test('dependent',[],'exact-web-routes-check')
    if full:
        from batches import execute
        execute(work,tree,env,runner,stage)
    from gate import check_dispatch
    check_dispatch(stage)
    stage['status']='partial'
    (work/'integration.json').write_text(json.dumps(stage,indent=2)+'\n')

if __name__=='__main__':
    integrate(Path(os.environ['TMPDIR']),{},prepare='reuse' not in sys.argv,full='full' in sys.argv,only_crate='batches' in sys.argv)
