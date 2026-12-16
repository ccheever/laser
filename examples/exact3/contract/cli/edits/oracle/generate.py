import shutil, re
from group_runner import work,oracle,run,rustc,evidence

def check():
    shutil.copyfile(oracle/'css_adapter.rs',work/'css_adapter.rs')
    for name in ('span','sha'):
        shutil.copyfile(oracle/'adapter'/(name+'.rs'),work/(name+'_adapter.rs'))
    (work/'reference.rs').write_text((oracle/'css.rs').read_text().split('fn emit(')[0])
    shutil.copyfile(oracle/'generated.rs',work/'generated.rs')
    rustc('generated','generated','-L','native=.','--extern','cli_k=libcli_k.rlib',deps=('contract_syntax','cssparser','serde_json'))
    log=run(2,'generated',['./generated'])
    totals={k:int(n) for k,n in re.findall(r'(\w+)=(\d+)',log)}
    print(totals)
    assert totals and all(n>=1_000_000 for k,n in totals.items() if k!='invalid')
    evidence['rungs']['2'][-1]['comparisons']=totals
