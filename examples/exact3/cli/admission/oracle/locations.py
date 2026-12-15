import shutil,json
import install_check

def compare(run,oracle,w,capture=False):
    src=run.tree/'cli/src/ops'
    shutil.copy(oracle/'path_cases.rs',w)
    for file in ['check','check_overlays','check_admit']:
        shutil.copy(src/(file+'.rs'),w)
    with (w/'check_admit.rs').open('a') as f:f.write('\n'+(oracle/'probe_paths.rs').read_text())
    run.link(w/'path_cases.rs','stockpaths')
    original=run.run(w/'stockpaths')
    print('Stock paths',len(original.splitlines()),flush=True)
    install_check.install(oracle,w/'check.rs',with_sites=True)
    run.link(w/'path_cases.rs','kpaths','--cfg','typed','-L','.','-lstatic=manual')
    actual=run.run(w/'kpaths')
    if original!=actual:
        for i,(x,y) in enumerate(zip(original.splitlines(),actual.splitlines())):
            if x!=y:raise AssertionError((i,x,y))
        raise AssertionError('different lengths')
    if capture:(oracle/'paths.jsonl').write_text(original)
    assert original.encode()==(oracle/'paths.jsonl').read_bytes()
    run.report['location_cases']=len(original.splitlines())
    print('K paths',run.report['location_cases'],flush=True)
    result=json.loads(run.run(w/'kpaths','generated'))
    assert result['cases']==1000000 and 0<result['lossy']<result['relative']<1000000
    run.report['generated_paths']=result
    print('Generated paths',result,flush=True)
