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
        if f.stem in ('bridge','activation'):
            if f.stem=="bridge":
                source=source[:source.index("/// Session-scoped CSS")]+source[source.index("/// One CSS family"): ]
            # Retain exactly those unported Rust functions listed in coverage.
            for name in re.findall(r'(?m)^pub fn (\w+)',s):
                source,n=re.subn(r'(?ms)^pub fn '+name+r'\b.*?^\}\n','',source)
                assert n==1,name
            if f.stem=='activation':
                source=source[:source.index('/// Whether the plan holds')]
            s=source.rstrip()+'\n'+s
        elif f.stem=='head':
            s=source[:source.index('/// Whether `id` lies')]+s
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
        if f.stem!="bench":
            shutil.copyfile(f,program/("main.rs" if f.stem=="vectors" else f.name))
    counts={}
    for pkg in ['exact-plan-kernel-helpers','exact-apple-stamp']:
        log=run('cargo','test','--offline','--locked','-p',pkg,cwd=tmp)
        (work/(pkg+'.log')).write_text(log)
        counts[pkg]=sum(int(n) for n in re.findall(r'test result: ok\. (\d+) passed',log))
        assert counts[pkg]==(9 if pkg.endswith('helpers') else 21),counts
    data=run("cargo","run","--offline","--locked","-q","-p","exact-plan-kernel-helpers","--example","vectors",cwd=tmp)
    (work/"integrated.tsv").write_text(data)
    if data!=Path("oracle/vectors.tsv").read_text():
        raise ValueError("adapter results changed, inspect $WORK/integrated.tsv")
    counts["adapter_vectors"]=len(data.splitlines())
    return counts
