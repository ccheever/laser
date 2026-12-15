"""Build the unmodified test suites against safe bindings in a private tree."""
from pathlib import Path
import os,shutil,subprocess

def stage(work, tree):
    root=work/'workspace'
    if not root.exists():
        shutil.copytree(tree,root,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    src=Path('oracle/adapter')
    cli=root/'contract/cli'
    for f in src.glob('*.rs'):
        dest=cli/'src'/f.name
        if not dest.exists() or dest.read_bytes()!=f.read_bytes(): shutil.copyfile(f,dest)
    # A separate module holds generated unsafe extern declarations. Keep
    # forbid(unsafe_code) in the library and use only its safe wrappers.
    lib=root/'projection'
    lib.mkdir(exist_ok=True)
    (lib/'Cargo.toml').write_text('''[package]
name="projection"
version="0.1.0"
edition="2024"
[lib]
path="projection.rs"
''')
    shutil.copyfile(work/'abi/projection.rs',lib/'projection.rs')
    shutil.copyfile(work/'libprojection.a',lib/'libprojection.a')
    (lib/'build.rs').write_text('''fn main() {
        println!("cargo:rustc-link-search=native={}",env!("CARGO_MANIFEST_DIR"));
        println!("cargo:rustc-link-lib=static=projection");
        println!("cargo:rerun-if-changed=libprojection.a");
    }
''')
    cargo=tree/'contract/cli/Cargo.toml'
    (cli/'Cargo.toml').write_text(cargo.read_text().replace('[dependencies]', '[dependencies]\nprojection = { path = "../../projection" }'))
    lock=(tree/'Cargo.lock').read_text()
    start=lock.index('dependencies = [',lock.index('\nname = "contract"\n'))+len('dependencies = [')
    (root/'Cargo.lock').write_text(lock[:start]+'\n "projection",'+lock[start:]+
        '\n[[package]]\nname = "projection"\nversion = "0.1.0"\n')
    return root

def suites():
    yield "engine-library",["cargo","test","--offline","--locked","-p","exact-core-engine","--features","development","--lib","--","--test-threads=1"]
    yield 'declarations',['cargo','test','--offline','--locked','-p','contract','--test','it','tests_decl::','--','--test-threads=1']
    for package,flags in [('contract',[]),('exact-agent-mcp',[]),('exact-core-engine',['--features','development'])]:
        yield package,['cargo','test','--offline','--locked','--no-fail-fast','-p',package,*flags,'--','--test-threads=1']


def count(log):
    import re
    # Include completed cases inside binaries that never printed a summary.
    lines=re.findall(r'^test (.+?) \.\.\. (ok|FAILED|ignored|$)',log,re.M)
    failed=[name for name,status in lines if status=='FAILED']
    aborted=[name for name,status in lines if not status]
    rec=dict(passed=sum(s=='ok' for _,s in lines),failed=len(failed),
             ignored=sum(s=='ignored' for _,s in lines),failures=failed,aborted=aborted)
    if 'Running tests/compiled_components.rs' in log:
        target=log.split('Running tests/compiled_components.rs')[1].split('test result:')[0]
        rec['compiled_components']=len(re.findall(r'^test .* \.\.\. ok$',target,re.M))
    return rec

def resume(run,name,root,log):
    import re
    # Keep the original result. Run every remaining case of tests/it
    # by exact name, even if the harness aborted on a small stack.
    if 'stack overflow' not in log or 'Running tests/it/' not in log:return ''
    args=['cargo','test','--offline','--locked','-p','contract','--test','it','--']
    inventory=run(3,name+'-list',*args,'--list',cwd=root)
    available=set(re.findall(r'^(\S+): test$',inventory,re.M))
    def names(output):
        return re.findall(r'^test (\S+)(?: - should panic)? \.\.\. ',output,re.M)
    first=names(log.split('Running tests/it/')[1].split('stack overflow')[0])
    attempted=set(first)
    assert len(first)==len(attempted) and attempted<=available
    assert available and attempted
    rest=sorted(available-attempted)
    if not rest:return ''
    continuation=run(3,name+'-remaining',*args,'--test-threads=1','--exact',*rest,cwd=root,required=False)
    assert sorted(names(continuation))==rest
    return continuation
