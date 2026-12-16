from pathlib import Path
import hashlib, json, os, re, shutil, subprocess, sys
base=Path(__file__).resolve().parent
rust=Path(os.environ['RUST_TREE']).resolve()
work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'forma-watch'
tree=work/'tree'
cli=tree/'contract/cli'
src=cli/'src'
adapter=base/'adapter'
def original(name):
    return (rust/'contract/cli/src'/('forma_'+name+'.rs')).read_text()
def splice(s,left,right,code):
    start=s.index(left)
    end=s.index(right,start+len(left))
    return s[:start]+code+'\n'+s[end:]
def install():
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=lambda p,n: ['target','.git'] if Path(p)==rust else [])
    shutil.copy(work/'abi/watch.rs',src/'fw.rs')
    checksum=hashlib.sha256((work/'libwatch.a').read_bytes()).hexdigest()
    (src/'main.rs').write_text((rust/'contract/cli/src/main.rs').read_text()+'\nmod fw; // '+checksum+'\n')
    assert not (rust/'contract/cli/build.rs').exists()
    (cli/'build.rs').write_text('fn main(){println!("cargo:rustc-link-search=native={}",env!("WATCH_LIB"));println!("cargo:rustc-link-lib=static=watch");}\n')
    s=splice(original('check'),'#[derive(Default)]\npub(super) struct Checker','/// What the background build reads',(adapter/'checker.rs').read_text())
    s=splice(s,'impl Checker {\n    /// A retention build made','#[cfg(test)]\nmod tests','')
    s=splice(s,'    match fingerprint(&job.dir','\n}', '''    let after = fingerprint(&job.dir,&job.inputs,&job.manifests)==job.print;
    match fw::cli_fw_build(true,after,built).unwrap() {
        1 => Outcome::Lost, 2 => Outcome::Built(true), 3 => Outcome::Built(false), _=>unreachable!()
    }''')
    (src/'forma_check.rs').write_text(s)
    s=splice(original('walk'),'fn row_names(','#[cfg(test)]\nmod row_names_tests',(adapter/'names.rs').read_text())
    (src/'forma_walk.rs').write_text(s)

filters=['forma_'+x+'::' for x in ['limits','resolve_batch','scrub_fold','retention_reuse','walk_cache','serve::check','serve::walk','serve::scrub']]
focus=['-p','contract','--test','it','--bin','contract','--']+filters
full=['--no-fail-fast','-p','contract','-p','exact-agent-mcp','--']
def suite(name,args,where):
    log=work/(name+'.log')
    cmd=['cargo','test','--offline','--locked']+args+['--test-threads=2']
    e=dict(os.environ,WATCH_LIB=str(work),RUST_MIN_STACK='16777216')
    with log.open('w') as f:
        r=subprocess.run(cmd,cwd=where,env=e,stdout=f,stderr=subprocess.STDOUT)
    text=log.read_text(errors='replace')
    cases=re.findall(r'^test (\S+) \.\.\. (ok|FAILED|ignored)',text,re.M)
    failed=sorted(n for n,status in cases if status=='FAILED')
    msgs=re.findall(r"^thread .*?panicked at .*\n(?:.*\n){0,3}",text,re.M)
    info=dict(command=' '.join(cmd),exit=r.returncode,passed=sum(s=='ok' for _,s in cases),ignored=sum(s=='ignored' for _,s in cases),failed=failed,
              output=[m[:500].replace(str(tree),'$TREE').replace(str(rust),'$RUST_TREE').replace(os.environ['CARGO_TARGET_DIR'],'$TARGET') for m in msgs])
    print(name,info['exit'],info['passed'],len(failed),flush=True)
    if not cases or (r.returncode and not failed): raise RuntimeError(text[-2400:])
    return info
if __name__=='__main__':
    install()
    suite('adapted-focus',focus,tree)
