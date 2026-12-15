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
    maximum,constants=constants.strip().split("\n")
    for name in ['strings','i18n','surface_arguments']:
        path=src/(name+'.rs')
        original=path.read_text()
        tests=original[original.index('#[cfg(test)]'):]
        body=(adapter/path.name).read_text()
        if name=="strings":
            body=body.replace("// MAX_STRING","/// Maximum expression byte length.\n"+maximum)
        if name=='i18n':
            # Reuse only type declarations, never the original method bodies.
            decls=''.join(original[original.index(a):original.index(b)] for a,b in [
                ('/// CLDR cardinal plural categories','impl PluralCategory'),
                ('/// One selector match','/// Compile and validate'),
                ('/// Compile-time catalog diagnostic','/// Audit all declared')])
            body=body.replace('// TYPES',decls+constants)
        if name=='surface_arguments':
            # These generic const constructors cannot call a foreign library.
            prefix=original[original.index('/// What begins'):original.index('/// Every record')]
            view=original[original.index('/// What a canvas'):original.index('/// What the canvases')]
            body=body.replace('// CONST_AND_VIEW',prefix+view)
        path.write_text(body+'\n'+tests)
        assert path.read_text().endswith(tests)
    run(3,env['PLAN_RUSTC'],'--edition=2021','--crate-name=plan_k','--crate-type=rlib',
        'textsabi/texts.rs','-L.','-lstatic=texts','-o','libplan_k.rlib')
    bindings=Path(env['CARGO_TARGET_DIR'])/'texts-abi'
    bindings.mkdir(exist_ok=True)
    shutil.copy(work/'libplan_k.rlib',bindings)
    env['RUSTFLAGS']=f'-Ldependency={bindings} --extern plan_k={bindings}/libplan_k.rlib'
    env["RUSTDOCFLAGS"]=env["RUSTFLAGS"]
    for package in ['exact-plan','exact-core-eval']:
        run(3,'cargo','test','--offline','--locked','-p',package,cwd=tree)
