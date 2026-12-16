"""Use Cargo's pinned dependency artifacts without writing to the reference."""
from pathlib import Path
import subprocess as sp, os, json, re, sys
here=Path(__file__).resolve().parent
tree=Path(os.environ['RUST_TREE']).resolve()
crate=tree/'engine/js-carrier'
work=Path(os.environ['JC_WORK'])
pkg='exact-engine-js-carrier'
tmp=Path(os.environ['CARGO_TARGET_DIR'])/'tmp'
tmp.mkdir(exist_ok=True)
env=dict(os.environ,CARGO_MANIFEST_DIR=str(crate),CARGO_TARGET_TMPDIR=str(tmp),
         TMPDIR=str(tmp),CARGO_NET_OFFLINE='true',RUST_TEST_THREADS='2')
cargo=['cargo','test','--offline','--locked','--no-run','--message-format=json','-p',pkg]

def collect():
    out=work/'cargo.jsonl'
    with out.open('w') as f:
        sp.run(cargo,cwd=tree,env=env,stdout=f,check=True)
    return out

def flags(out):
    libs={}
    dirs=set()
    binaries={}
    for line in out.read_text().splitlines():
        m=json.loads(line)
        if m['reason']=='build-script-executed':
            dirs.update(m['linked_paths'])
        if m['reason']!='compiler-artifact': continue
        target=m['target']['name']
        if m.get('executable') and str(crate) in m['manifest_path']:
            binaries[target]=m['executable']
        for name in m['filenames']:
            if name.endswith(('.rlib','.dylib','.so')):
                libs[target]=name
                dirs.add('dependency='+str(Path(name).parent))
    extern=[]
    for name in re.findall(r'^([\w-]+) = ',(crate/'Cargo.toml').read_text(),re.M):
        if name in ('name','publish'): continue
        key=name.replace('-','_')
        extern+=['--extern',key+'='+libs[key]]
    common=['rustc','--edition=2021','-C','debuginfo=0','-L',str(work)]
    for d in sorted(dirs):
        common+=['-L',d]
    return common+extern,libs[pkg.replace('-','_')],binaries

def compile_all(out,only=None):
    base,reference,binaries=flags(out)
    def build(*args):
        sp.run([*base,*args],env=env,cwd=work,check=True)
    if only!='adapter':
        build('--extern','exact_engine_js_carrier='+reference,here/'vectors.rs','-o','vectors')
    if only=='vectors':return
    adapter=here/'adapter/lib.rs'
    build('--crate-type=rlib','--crate-name=exact_engine_js_carrier',adapter,'-lstatic=jc','-o','libadapter.rlib')
    build('--test','--crate-name=exact_engine_js_carrier',adapter,'-lstatic=jc','-o','exact_engine_js_carrier')
    for test in sorted((crate/'tests').glob('*.rs')):
        build('--test',test,'--extern','exact_engine_js_carrier=libadapter.rlib','-o',test.stem)
    build('--test',here/'live.rs','--extern','exact_engine_js_carrier=libadapter.rlib','-o','live')
    return binaries

def suite(exes,tag,timeout=600):
    report={}
    for name,path in sorted(exes.items()):
        log=work/(tag+'-'+name+'.log')
        print(tag,name,flush=True)
        with log.open('w') as f:
            try:
                exit_code=sp.run([path],cwd=crate,env=dict(env,TMPDIR=str(tmp.parent.parent)),stdout=f,stderr=sp.STDOUT,timeout=timeout).returncode
            except sp.TimeoutExpired:
                exit_code='timeout'
        text=log.read_text(errors='replace')
        totals=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored;',text)
        counts=list(map(int,totals[-1])) if totals else [0,0,0]
        passed,failed,ignored=counts
        statuses=re.findall(r'^test (\S+) \.\.\. (ok|FAILED|ignored)$',text.split('\nfailures:\n')[0],re.M)
        if exit_code==0:
            assert len(totals)==1 and len(statuses)==sum(counts) and passed and not failed
        report[name]=dict(exit=exit_code,passed=passed,failed=failed,ignored=ignored,
                          succeeded=[n for n,s in statuses if s=='ok'],
                          failures=[n for n,s in statuses if s=='FAILED'])
        print(exit_code,counts,flush=True)
    (work/(tag+'.json')).write_text(json.dumps(report,indent=2))
    return report

if __name__=='__main__':
    if sys.argv[1]=='collect':collect()
    else:compile_all(work/'cargo.jsonl',sys.argv[1])

def probes(out):
    import shutil
    base,reference,_=flags(out)
    rows=[]
    for tag,source in [('stock',crate/'src'),('adapter',here/'adapter')]:
        dest=work/(tag+'-private')
        dest.mkdir(exist_ok=True)
        for p in source.glob('*.rs'):shutil.copyfile(p,dest/p.name)
        shutil.copyfile(here/'probes.rs',dest/'probes.rs')
        with (dest/'lib.rs').open('a') as f:f.write('\n#[cfg(test)] mod probes;\n')
        exe=dest/'extra'
        sp.run([*base,'--test',dest/'lib.rs','-o',exe]+(['-lstatic=jc'] if tag=='adapter' else []),
               cwd=work,env=env,check=True)
        result=sp.run([exe,'probes::','--nocapture','--test-threads=1'],cwd=crate,env=env,stdout=sp.PIPE,stderr=sp.STDOUT,text=True)
        (dest/'probe.log').write_text(result.stdout)
        print(result.stdout,flush=True)
        captures=re.findall(r'(?:fault CallFailure |large "|work Work ).*',result.stdout)
        if result.returncode==0:
            assert '3 passed; 0 failed' in result.stdout and len(captures)==4
        rows.append(dict(exit=result.returncode,observations=captures))
    return rows

def login(out):
    base,reference,_=flags(out)
    # Only this separate probe needs access to the private fixture functions.
    # The stock account_ibex binary above always compiles the original file.
    account=crate/'tests/account_ibex.rs'
    support=(account.parent/'../../../auth/door/tests/support/mod.rs').resolve()
    src=account.read_text().replace('"../../../auth/door/tests/support/mod.rs"',json.dumps(str(support)))
    probe=work/'login.rs'
    probe.write_text(src+'\n'+(here/'login.rs').read_text())
    result={}
    for tag,lib in [('stock',reference),('adapter',str(work/'libadapter.rlib'))]:
        exe=work/('login-'+tag)
        sp.run([*base,'--test',probe,'--extern','exact_engine_js_carrier='+lib,'-o',exe],env=env,cwd=work,check=True)
        run=sp.run([exe,'--exact','jc_unconsumed_and_held_calls','--nocapture'],cwd=crate,
                   env=dict(env,TMPDIR=str(tmp.parent.parent)),stdout=sp.PIPE,stderr=sp.STDOUT,text=True)
        (work/(tag+'-login.log')).write_text(run.stdout)
        print(tag,run.stdout,flush=True)
        result[tag]=dict(exit=run.returncode,counts=re.findall(r'retired (\d+ \d+ \d+ \d+ \d+)',run.stdout))
    return result
