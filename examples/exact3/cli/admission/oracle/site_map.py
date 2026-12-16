import shutil
from site_faults import controls

def compare(run,oracle,w):
    shutil.copy(oracle/'site_map_cases.rs',w)
    shutil.copy(oracle/'adapter/site_map.rs',w)
    run.link(w/'site_map_cases.rs','site_map_cases','-L','.','-lstatic=manual')
    result=run.run(w/'site_map_cases').split()
    assert result==['1000000','0']
    run.report['site_map']=dict(calls=int(result[0]),maps=int(result[0])//64)
    print('Site map',result,flush=True)
