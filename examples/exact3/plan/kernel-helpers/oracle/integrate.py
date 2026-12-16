import os,re,shutil,subprocess
from pathlib import Path

def overlay(rust,work):
    tmp=work/'integrated'
    if not tmp.exists():shutil.copytree(rust,tmp,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    package=tmp/'plan/kernel-helpers'
    dest=package/'src'
    adapters=Path('oracle/adapter')
    for f in adapters.glob('*.rs'):
        if f.stem=='build':
            shutil.copyfile(f,package/'build.rs')
            continue
        s=f.read_text()
        orig=rust/'plan/kernel-helpers/src'/f.name
        source=orig.read_text() if orig.exists() else ''
        if f.stem=='bridge':
            def excerpt(a,b):
                return source[source.index(a):source.index(b,source.index(a))]
            s=(excerpt('use exact_kernel_style','use std::collections')+
               excerpt('/// One CSS family','/// Members of a runtime')+
               excerpt('/// Why a binding','\n}\n')+'\n}\n'+
               s)
        elif f.stem=='activation':
            s=source[source.index('use exact_plan::{'):source.index('/// The viewport comparisons')].replace('{Media, Reads}','Media').replace('BindingKind, ','')+s
        elif f.stem=='head':
            s=source[:source.index('impl Head {')]+source[source.index('/// A node as the head'):source.index('/// Whether `id` lies')]+s
        elif f.stem=='design':
            s=source[source.index('/// One token'):source.index('impl Scrub')]+s
        elif f.stem=='uses':
            s=source[source.index('#[derive'):source.index('    /// The name an entry')]+'}\n'+s
        elif f.stem=='decorations':
            s=source[source.index('pub const ATOM_FACE_FIELDS'):source.index('/// Convert the compiler\'s positional `AtomFace')]+s
        if '#[cfg(test)]' in source:
            tests=source[source.index('#[cfg(test)]'):]
            s+='\n'+tests
        (dest/f.name).write_text(s)
    return tmp

def integrate(rust,work,run):
    tmp=overlay(rust,work)
    os.environ['KH_DIR']=str(work)
    # Harness modules live below one binary, including on repeated runs.
    examples=Path("plan/kernel-helpers/examples")
    installed=tmp/examples
    installed.mkdir(exist_ok=True)
    for f in (work/"stock"/examples).glob("*.rs"):
        (installed/f.name).unlink(missing_ok=True)
    program=installed/"vectors"
    program.mkdir(exist_ok=True)
    for f in (work/"stock"/examples).glob("*.rs"):
        if f.stem=="covered":
            (program/f.name).write_text("pub use exact_plan_kernel_helpers::head::covered;\n")
        elif f.stem!="bench":
            shutil.copyfile(f,program/("main.rs" if f.stem=="vectors" else f.name))
    counts={}
    packages=['exact-plan-kernel-helpers','exact-apple-stamp']
    original={pkg:run("cargo","test","--offline","--locked","-p",pkg,cwd=rust) for pkg in packages}
    for pkg in packages:
        command=('cargo','test','--offline','--locked','-p',pkg)
        pristine=original[pkg]
        log=run(*command,cwd=tmp)
        (work/(pkg+'.log')).write_text(log)
        counts[pkg]=sum(int(n) for n in re.findall(r'test result: ok\. (\d+) passed',log))
        reference=sum(int(n) for n in re.findall(r'test result: ok\. (\d+) passed',pristine))
        def tests(output):
            return sorted(re.findall(r"^test (.*?) \.\.\. ok$",output,re.M))
        assert tests(log)==tests(pristine)
        assert reference and counts[pkg]==reference,(pkg,reference,counts[pkg])
    data=run("cargo","run","--offline","--locked","-q","-p","exact-plan-kernel-helpers","--example","vectors",cwd=tmp)
    (work/"integrated.tsv").write_text(data)
    if data!=Path("oracle/vectors.tsv").read_text():
        raise ValueError("adapter results changed, inspect $WORK/integrated.tsv")
    counts["adapter_vectors"]=len(data.splitlines())
    from skip import guard
    counts['early_returns']=guard(tmp,work,run,data)
    # Rust's integer overflow follows overflow-checks, not debug-assertions
    # (release Rust wraps). With each set off alone, the stock crate and
    # the adapter must still print the same vectors.
    target=Path(os.environ['CARGO_TARGET_DIR'])
    saved=dict(os.environ)
    try:
        for checks,assertions in (('false','true'),('true','false')):
            os.environ.update(CARGO_PROFILE_DEV_OVERFLOW_CHECKS=checks,CARGO_PROFILE_DEV_DEBUG_ASSERTIONS=assertions,
                              CARGO_TARGET_DIR=str(target/f'overflow-{checks}-assertions-{assertions}'))
            pair=[run("cargo","run","--offline","--locked","-q","-p","exact-plan-kernel-helpers","--example","vectors",cwd=tree)
                  for tree in (work/"stock",tmp)]
            if pair[0]!=pair[1]:
                (work/f"overflow-{checks}.tsv").write_text(pair[1])
                raise ValueError(f"adapter differs with overflow-checks={checks} debug-assertions={assertions}")
            counts[f'overflow_checks_{checks}_debug_assertions_{assertions}']=len(pair[0].splitlines())
    finally:
        os.environ.clear()
        os.environ.update(saved)
    return counts
