import os,shutil

def compare(run,oracle,w):
    shutil.copy(oracle/'site_map_cases.rs',w)
    shutil.copy(oracle/'adapter/site_map.rs',w)
    run.link(w/'site_map_cases.rs','site_map_cases','-L','.','-lstatic=manual')
    result=run.run(w/'site_map_cases').split()
    assert result==['1000000','0']
    run.report['site_map']=dict(calls=1000000,maps=15625)
    print('Site map',result,flush=True)

def controls(run,oracle,w):
    src=(oracle/'adapter/site_map.rs').read_text()
    start=src.index('        let mut ids=')
    end=src.index('\n    }',start)
    controls={}
    for name,text in [('skip',src[:start]+'        vec![]'+src[end:]),
                      ('replace',src.replace('return ids;', 'return vec![0,0,0];'))]:
        (w/'site_map.rs').write_text(text)
        run.link(w/'site_map_cases.rs','control_map','-L','.','-lstatic=manual')
        os.environ['XCLI_CONTROL']='1'
        try:result=run.run(w/'control_map').split()
        finally:del os.environ['XCLI_CONTROL']
        assert result==['2048','32'],result
        controls[name]=int(result[1])
    (w/'site_map.rs').write_text(src)
    run.report['site_map_controls']=controls
    print('Site map controls',controls,flush=True)
