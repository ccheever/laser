"""Run unmodified tests on an isolated copy with K bindings linked at runtime."""
import json,os,re,shlex,shutil,subprocess,sys,tempfile
from pathlib import Path
import integrate


def suite(work,rust,run,clean,stage,full=True):
    tree=integrate.install(work,rust,run)
    for name in ['src/app_data_tests.rs','src/app_data_publication_tests.rs','tests/caltrain-home/home_data.rs','tests/authored_data.rs']:
        assert (tree/'web'/name).read_bytes()==(rust/'web'/name).read_bytes()
    settings=dict(os.environ,WEB_LIB_DIR=str(work),TMPDIR=str(work),RUST_TEST_THREADS='1',
                  CARGO_PROFILE_TEST_DEBUG='0',CARGO_PROFILE_DEV_DEBUG='0',CARGO_NET_OFFLINE='true',
                  NODE_OPTIONS='--require="'+str(Path('../oracle/tempdir.cjs').resolve())+'"')
    offline=[]
    if sys.platform=='linux':
        offline=[sys.executable,'-B',str(Path('../oracle/offline.py').resolve())]
    stage['internet_sockets_disabled']=bool(offline)
    stage['complete']=False

    def execute(label,package,*args,**extra):
        command=offline+['cargo','test','--locked','--offline','--no-fail-fast','-p',package,*args]
        label_cmd=clean(shlex.join(command)).replace(str(Path('..').resolve()),'$WEB')
        stage['commands'].append(label_cmd)
        print(label_cmd,flush=True)
        file=work/(label+'.log')
        with file.open('w') as stream:
            p=subprocess.run(command,cwd=tree,stdout=stream,stderr=subprocess.STDOUT,env=dict(settings,**extra))
        text=file.read_text(errors='replace')
        totals=[0,0,0]
        for section in re.split(r'(?m)(?=^ +(?:Running [^\n]+\.rs \(|Doc-tests ))',text):
            summaries=re.findall(r'(?m)^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',section)
            if summaries:
                for i,value in enumerate(summaries[-1]): totals[i]+=int(value)
        info=dict(exit=p.returncode,passed=totals[0],failed=totals[1],ignored=totals[2])
        stage[label]=info
        if p.returncode:
            err=re.sub(r'(?m)^test [^\n]+ \.\.\. (?:ok|ignored[^\n]*)\n','',text)
            out=Path('oracle/failures',label+'.txt')
            out.parent.mkdir(exist_ok=True)
            out.write_text(clean(err))
            info['output']=str(out)
        (work/'suite.json').write_text(json.dumps(stage,indent=2)+'\n')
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
        binary=Path(os.environ['CARGO_TARGET_DIR'])/'debug/exact-web-bake'
        if binary.exists():
            execute('rust-fixtures','exact-static-web','--lib','--','--ignored',
                    'app_data::tests::publication::rust_app_data_',
                    'app_data::tests::publication::seeded_rust_app_data_',
                    EXACT_WEB_BAKE=str(binary),EXACT_APP_DATA_PRODUCT=str(tmp/'rust'))
    if full:
        execute('exact-static-web','exact-static-web')
    stage['complete']=full and all(stage.get(k,{}).get('exit')==0 and stage[k]['passed'] for k in
        ('app-data','home-data','authored-data','exact-web-bake','browser-fixtures','rust-fixtures','exact-static-web'))
    return stage['complete']


if __name__=='__main__':
    stage={'commands':[]}
    work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'webdata'
    def clean(text):
        return text.replace(str(work),'$TMPDIR').replace(os.environ['CARGO_TARGET_DIR'],'$CARGO_TARGET_DIR').replace(os.environ['HOME'],'$HOME')
    def run(*args):
        stage['commands'].append(clean(shlex.join(list(map(str,args)))))
        subprocess.run(args,check=True)
    ok=suite(work,Path(os.environ['RUST_TREE']),run,clean,stage,'--scope' not in sys.argv)
    (work/'suite.json').write_text(json.dumps(stage,indent=2)+'\n')
    sys.exit(0 if ok else 1)
