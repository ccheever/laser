import os, shutil
from pathlib import Path

def integrate(run,work,rust,oracle,env):
    # Keep the entire pinned workspace layout and its tests in scratch.
    tree=work/'rust'
    shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    src=tree/'plan/src'
    adapter=oracle/'adapter'
    (src/'strings').mkdir(exist_ok=True)
    (src/'strings/wire.rs').write_text((oracle/'wire.rs').read_text().replace('use exact_plan::','use crate::'))
    env['PLAN_BINDINGS']=str(work/'textsabi/texts.rs')
    run(3,env['PLAN_RUSTC'],'--edition=2021',adapter/'constants.rs','-L.','-lstatic=texts','-o','constants')
    constants=run(3,'./constants')
    for name in ['strings','i18n']:
        path=src/(name+'.rs')
        original=path.read_text()
        tests=original[original.index('#[cfg(test)]'):]
        body=(adapter/path.name).read_text()
        if name=='i18n':
            # Reuse only type declarations, never the original method bodies.
            decls=''.join(original[original.index(a):original.index(b)] for a,b in [
                ('/// CLDR cardinal plural categories','impl PluralCategory'),
                ('/// One selector match','/// Compile and validate'),
                ('/// Compile-time catalog diagnostic','/// Audit all declared')])
            body=body.replace('// TYPES',decls+constants)
        path.write_text(body+'\n'+tests)
        assert path.read_text().endswith(tests)
    run(3,env['PLAN_RUSTC'],'--edition=2021','--crate-name=plan_k','--crate-type=rlib',
        'textsabi/texts.rs','-L.','-lstatic=texts','-o','libplan_k.rlib')
    env['RUSTFLAGS']=f'-Ldependency={work} --extern plan_k={work}/libplan_k.rlib'
    env["RUSTDOCFLAGS"]=env["RUSTFLAGS"]
    for package in ['exact-plan','exact-core-eval']:
        run(3,'cargo','test','--offline','--locked','-p',package,cwd=tree)
