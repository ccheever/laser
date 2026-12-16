"""Run unmodified tests on an isolated copy with K bindings linked at runtime."""
import hashlib,json,os,re,shlex,shutil,subprocess,sys,tempfile
from pathlib import Path
import integrate
import threading
from concurrent.futures import ThreadPoolExecutor


def suite(work,rust,run,clean,stage,full=True,resume=False):
    if resume:
        stage.update(json.loads((work/'suite.json').read_text()))
        tree=work/'linked'
    else:
        tree=integrate.install(work,rust,run)
        stage['compiler_pin']=os.environ['K_PIN']
        stage['archive_sha256']=hashlib.sha256((work/'libwebdata.a').read_bytes()).hexdigest()
    for name in ['src/app_data_tests.rs','src/app_data_publication_tests.rs','tests/caltrain-home/home_data.rs','tests/authored_data.rs']:
        assert (tree/'web'/name).read_bytes()==(rust/'web'/name).read_bytes()
    settings=dict(os.environ,WEB_LIB_DIR=str(work),TMPDIR=str(work),RUST_TEST_THREADS='1',
                  CARGO_PROFILE_TEST_DEBUG='0',CARGO_PROFILE_DEV_DEBUG='0',CARGO_NET_OFFLINE='true',
                  NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"')
    offline=[]
    if sys.platform=='linux':
        offline=['python3','-B',str(Path('../oracle/offline.py').resolve())]
    stage['internet_sockets_disabled']=bool(offline)
    stage['complete']=False

    lock=threading.Lock()
    def execute(label,package,*args,targets=None,**extra):
        if resume and label in stage and label!='rust-fixtures':
            return
        if resume and label=='rust-fixtures' and stage.get(label,{}).get('exit')==0:
            return
        trace=work/(label+'.trace')
        trace.unlink(missing_ok=True)
        command=offline+['cargo','test','--locked','--offline','--no-fail-fast','-p',package,*args]
        label_cmd=clean(shlex.join(command)).replace(str(Path('..').resolve()),'$WEB')
        stage['commands'].append(label_cmd)
        print(label_cmd,flush=True)
        file=work/(label+'.log')
        with file.open('w') as stream:
            p=subprocess.run(command,cwd=tree,stdout=stream,stderr=subprocess.STDOUT,env=dict(settings,WEB_DATA_TRACE=str(trace),**extra))
        text=file.read_text(errors='replace')
        totals=[0,0,0]
        for section in re.split(r'(?m)(?=^ +(?:Running [^\n]+\.rs \(|Doc-tests ))',text):
            summaries=re.findall(r'(?m)^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',section)
            if summaries:
                for i,value in enumerate(summaries[-1]): totals[i]+=int(value)
        info=dict(exit=p.returncode,passed=totals[0],failed=totals[1],ignored=totals[2])
        if trace.exists():
            records=info['publication_calls']={}
            for line in trace.read_text().splitlines():
                name,op=line.split()
                calls=records.setdefault(name,{})
                calls[op]=calls.get(op,0)+1
        if p.returncode:
            text=re.sub(r'(?m)^ +(?:Compiling |Blocking waiting )[^\n]*\n','',text)
            err=re.sub(r'(?m)^test [^\n]+ \.\.\. (?:ok|ignored[^\n]*)\n','',text)
            out=Path('oracle/failures',label+'.txt')
            out.parent.mkdir(exist_ok=True)
            out.write_text('\n'.join(line.rstrip() for line in clean(err).splitlines())+'\n')
            info['output']=str(out)
        if targets: info['targets']=targets
        with lock:
            stage[label]=info
            tmp=work/'suite-staging.json'
            tmp.write_text(json.dumps(stage,indent=2)+'\n')
            tmp.replace(work/'suite.json')
        print(label,info,flush=True)

    execute('app-data','exact-static-web','--lib','--','app_data::')
    execute('home-data','exact-static-web','--test','caltrain-home','--','home_data::')
    execute('authored-data','exact-static-web','--test','authored_data')
    execute('exact-web-bake','exact-web-bake')
    with tempfile.TemporaryDirectory(dir=work) as tmp:
        tmp=Path(tmp)
        execute('browser-fixtures','exact-static-web','--lib','--','--ignored',
                'app_data::tests::baked_guard_browser_publications',
                'app_data::tests::publication::app_data_trial_control',
                'app_data::tests::publication::app_data_browser_publications',
                EXACT_ARRANGEMENT_OUT=str(tmp/'arms'),EXACT_APP_DATA_TRIAL=str(tmp/'control'),
                EXACT_APP_DATA_PRODUCT=str(tmp/'typescript'))
        execute('authored-fixtures','exact-static-web','--test','authored_data','--','--ignored',
                'publish_browser_fixtures',EXACT_AUTHORED_DATA_ORIGIN='https://example.test',
                EXACT_AUTHORED_DATA_OUT=str(tmp/'authored'))
        binary=Path(os.environ['CARGO_TARGET_DIR'])/'debug/exact-web-bake'
        if binary.exists():
            execute('rust-fixtures','exact-static-web','--lib','--','--ignored',
                    'app_data::tests::publication::rust_app_data_',
                    'app_data::tests::publication::seeded_rust_app_data_',
                    EXACT_WEB_BAKE=str(binary),EXACT_APP_DATA_PRODUCT=str(tmp/'rust'))
    execute('web-library','exact-static-web','--lib')
    execute('web-doc','exact-static-web','--doc')
    source=(rust/'web/src/app_data_publication_tests.rs').read_text()
    expected={'app_data::tests::publication::'+name for name in re.findall(
        r'(?m)^#\[test\]\n(?:#\[ignore[^\n]*\n)?fn (\w+)',source)}
    seen={name for label in ['app-data','browser-fixtures','rust-fixtures']
          for name in stage.get(label,{}).get('publication_calls',{})}
    stage['publication_tests']=dict(expected=len(expected),traced=len(expected&seen),missing=sorted(expected-seen))
    # Test binaries for this package exceed 150 MiB each on Linux. Use
    # metadata to preserve custom test paths, and unlink only executables
    # made under the current scratch target after Cargo has run each batch.
    batches=[]
    if full:
        metadata=json.loads(subprocess.check_output(['cargo','metadata','--offline','--locked','--no-deps','--format-version','1'],cwd=tree))
        package=next(p for p in metadata['packages'] if p['name']=='exact-static-web')
        tests=sorted(t['name'] for t in package['targets'] if 'test' in t['kind'] and t['name']!='authored_data')
        target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
        def run_batch(label,batch):
            execute(label,'exact-static-web',*[a for t in batch for a in ('--test',t)],targets=batch)
            text=(work/(label+'.log')).read_text(errors='replace')
            for binary in re.findall(r'(?m)^ +Running tests/[^\n]+ \(([^\n]+)\)$',text):
                exe=Path(binary).resolve()
                if target in exe.parents and any(exe.name.startswith(t.replace('-','_')+'-') for t in batch):
                    exe.unlink(missing_ok=True)
        # Start the long mechanism test alongside the other targets.
        # Cargo serializes compilation in this target directory. Each
        # invocation still runs a single test thread and has its own log.
        jobs={'web-batch-'+str(i//4):tests[i:i+4] for i in range(0,len(tests),4)}
        batches=list(jobs)
        matrix=next(k for k,v in jobs.items() if 'mechanism_matrix' in v)
        with ThreadPoolExecutor(max_workers=1) as pool:
            task=pool.submit(run_batch,matrix,jobs.pop(matrix))
            for label,batch in jobs.items(): run_batch(label,batch)
            task.result()
    stage['complete']=full and bool(expected) and seen==expected and all(stage[k]['exit']==0 for k in batches+['web-doc']) and all(stage.get(k,{}).get('exit')==0 and stage[k]['passed'] for k in
        ('app-data','home-data','authored-data','exact-web-bake','browser-fixtures','rust-fixtures','authored-fixtures','web-library'))
    return stage['complete']


if __name__=='__main__':
    stage={'commands':[]}
    work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'webdata'
    def clean(text):
        return text.replace(str(Path('..').resolve()),'$WEB').replace(str(work),'$TMPDIR').replace(os.environ['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR').replace(os.environ['HOME'],'$HOME')
    def run(*args):
        stage['commands'].append(clean(shlex.join(list(map(str,args)))))
        subprocess.run(args,check=True)
    ok=suite(work,Path(os.environ['RUST_TREE']),run,clean,stage,'--scope' not in sys.argv,'--resume' in sys.argv)
    (work/'suite.json').write_text(json.dumps(stage,indent=2)+'\n')
    sys.exit(0 if ok else 1)
