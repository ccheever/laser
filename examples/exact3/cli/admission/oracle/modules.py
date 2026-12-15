import json,shutil
import install_module

def compare(run,oracle,w,capture=False):
    shutil.copy(run.tree/'cli/src/ops/module.rs',w)
    shutil.copy(oracle/'module_cases.rs',w)
    run.link(w/'module_cases.rs','stockmodule')
    original=run.run(w/'stockmodule')
    print('Stock module calls',len(original.splitlines()),flush=True)
    install_module.install(oracle,w/'module.rs')
    run.link(w/'module_cases.rs','kmodule','--cfg','typed','-L','.','-lstatic=manual')
    actual=run.run(w/'kmodule')
    if original!=actual:
        for i,(x,y) in enumerate(zip(original.splitlines(),actual.splitlines())):
            if x!=y:raise AssertionError((i,x,y))
        raise AssertionError('different lengths')
    # The two binaries use exactly the same temporary app. Only the
    # durable copy substitutes the variable per-run directory.
    saved=original.replace(str(w.resolve())+'/app/', '$WORK/app/').replace(str(w)+'/app/', '$WORK/app/')
    if capture:(oracle/'modules.jsonl').write_text(saved)
    assert saved.encode()==(oracle/'modules.jsonl').read_bytes()
    run.report['module_calls']=len(actual.splitlines())
    print('Module calls',run.report['module_calls'],flush=True)

def generated(run,oracle,w):
    text=(run.tree/'cli/src/ops/module.rs').read_text()
    core=text[text.index('    let mut doc: Value'):text.index('    let modules = app.join("modules")')]
    (w/'manifest.rs').write_text(
        'fn manifest(original: &[u8], package: &str) -> Result<String,String> {\n'+core+
        '    Ok(format!("{doc:#}\\n"))\n}\n')
    shutil.copy(oracle/'generated_module.rs',w)
    run.link(w/'generated_module.rs','manifests','-L','.','-lstatic=manual')
    results=json.loads(run.run(w/'manifests'))
    assert sum(results['counts'])==1000000 and min(results['counts'])>0 and results['retries']>0
    run.report['generated_manifest']=results
    print('Generated manifests',results,flush=True)
