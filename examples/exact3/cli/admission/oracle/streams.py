import json,os,shutil
from pathlib import Path
import install_check

CRATES=('contract','contract_syntax','contract_lower','serde','exact_apple_tool','exact_core_link',
        'exact_core_plan','exact_macos','exact_plan','exact_schema','exact_static_web','exact_module_schema','tempfile','contract_types')

def compare(run,oracle,w,capture=False):
    src=run.tree/'cli/src/ops'
    for name in ['check','check_overlays','check_admit']:
        shutil.copy(src/(name+'.rs'),w)
    shutil.copy(oracle/'stream_cases.rs',w)
    parse=Path('parse/oracle/adapter/parse.rs').read_text()
    (w/'parse.rs').write_text(parse[parse.index('pub(crate) struct Reader'):parse.index('    fn fix(')]+'}\n')
    with (w/'check.rs').open('a') as f:f.write('\n'+(oracle/'probe.rs').read_text())
    run.link(w/'stream_cases.rs','stockstream',crates=CRATES)
    original=run.run(w/'stockstream',stdin='')
    print('Stock',len(original.splitlines()),flush=True)
    if capture:(oracle/'stream.jsonl').write_text(original)
    assert original.encode()==(oracle/'stream.jsonl').read_bytes()
    install_check.install(oracle,w/'check.rs',with_sites=True)
    run.link(w/'stream_cases.rs','kstream','--cfg','typed','-L','.','-lstatic=manual')
    actual=run.run(w/'kstream',stdin='')
    if actual!=original:
        for i,(x,y) in enumerate(zip(original.splitlines(),actual.splitlines())):
            if x!=y:raise AssertionError((i,x,y))
        raise AssertionError('different lengths')
    run.report['stream_cases']=len(actual.splitlines())
    print('Stream cases',run.report['stream_cases'],flush=True)

def generated(run,oracle,w):
    text=(run.tree/'cli/src/ops/check_overlays.rs').read_text()
    (w/'shape.rs').write_text(text[text.index('#[derive('):text.index('pub(super) fn read(')])
    shutil.copy(oracle/'generated.rs',w)
    run.link(w/'generated.rs','buffers','-L','.','-lstatic=manual')
    results=json.loads(run.run(w/'buffers'))
    assert results['cases']==1000000 and 0<results['buffers']<1000000 and 0<results['paths']<1000000
    run.report['generated_buffers']=results
    print('Generated buffers',results,flush=True)
