import re,shutil
import install_check

def compare(run,oracle,w,capture=False):
    src=run.tree/'cli/src/ops'
    for name in ['check','check_overlays','check_admit']:
        shutil.copy(src/(name+'.rs'),w)
    shutil.copy(oracle/'site_cases.rs',w)
    shutil.copy(run.tree/'cli/tests/table/authored.rs',w)
    rust=(run.tree/'engine/core-plan/src/lists.rs').read_text().split('fn repairs()')[1].split('\n}')[0]
    keys=re.findall(r'\(\s*"([^"]+)",',rust)
    assert len(keys)==len(set(keys))==32, keys
    (w/'list_keys').write_text('\n'.join(keys))
    with (w/'check_admit.rs').open('a') as f:f.write('\n'+(oracle/'probe_admit.rs').read_text())
    run.link(w/'site_cases.rs','stocksites')
    original=run.run(w/'stocksites',stdin='')
    print('Stock sites',len(original.splitlines()),flush=True)
    if capture:(oracle/'sites.jsonl').write_text(original)
    assert original.encode()==(oracle/'sites.jsonl').read_bytes()
    install_check.install(oracle,w/'check.rs',with_sites=True)
    run.link(w/'site_cases.rs','ksites','--cfg','typed','-L','.','-lstatic=manual')
    actual=run.run(w/'ksites',stdin='')
    if actual!=original:
        for i,(x,y) in enumerate(zip(original.splitlines(),actual.splitlines())):
            if x!=y:raise AssertionError((i,x,y))
        raise AssertionError('different lengths')
    run.report['admission_cases']=len(actual.splitlines())
    print('Admission cases',run.report['admission_cases'],flush=True)
