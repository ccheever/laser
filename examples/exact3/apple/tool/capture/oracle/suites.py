import os, re, subprocess, sys, platform
from pathlib import Path
from workspace import work, tree

def env():
    vars=os.environ.copy()
    home=work/'home'
    home.mkdir(exist_ok=True)
    for key,name in [('CARGO_HOME','.cargo'),('RUSTUP_HOME','.rustup')]:
        vars.setdefault(key,str(Path.home()/name))
    vars.update(HOME=str(home),CLANG_MODULE_CACHE_PATH=str(home/'clang'),
                SWIFT_MODULECACHE_PATH=str(home/'swift'),XDG_CACHE_HOME=str(home/'cache'))
    return vars

def suite(label,name,args):
    cmd=['cargo','test','--offline','--locked','-p',*args]
    logfile=work/f'{label}-{name}.log'
    print(' '.join(cmd),flush=True)
    with logfile.open('w') as log:
        rc=subprocess.run(cmd,cwd=tree,env=env(),stdout=log,stderr=subprocess.STDOUT).returncode
    output=logfile.read_text()
    results=re.findall(r'test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out',output)
    if not results:
        raise RuntimeError(output[-1800:])
    passed,failed,ignored,_,filtered=map(int,results[-1])
    names=re.findall(r'^test (\S+) \.\.\. FAILED',output,re.M)
    if (rc and not failed) or len(names)!=failed: raise RuntimeError(output[-1800:])
    row=dict(command=' '.join(cmd),exit=rc,passed=passed,failed=names,ignored=ignored,filtered=filtered)
    print(row,flush=True)
    return row

def suites(label):
    jobs={
        'capture':['exact-apple-tool','--lib','--','--test-threads=1','build::captured_inputs::','build::sharing::'],
        'dependent':['exact-macos','--lib','--','--test-threads=1'],
        'callbacks':['exact-apple-tool','--test','native_callbacks','--','--test-threads=1'],
        'clipboard':['exact-apple-tool','--test','clipboard'],
        'url':['exact-apple-tool','--test','open_url','--','--test-threads=1','open_url_opens_only_allowed_schemes_from_complete_commands'],
    }
    return {key:suite(label,key,args) for key,args in jobs.items()}

if __name__=='__main__':
    import json
    label=sys.argv[1]
    (work/(label+'.json')).write_text(json.dumps(suites(label)))

def extended(label):
    result={}
    for key,args in [
        ('library',['--lib','--','--test-threads=1','--skip','terminating_an_exited_process_is_done_and_a_refused_signal_is_not']),
        ('release',['--test','open_url','--','--test-threads=1','open_url_release_links_only_for_url_opens'])
    ]:
        result[key]=suite(label,key,['exact-apple-tool']+args)
        import json
        (work/(label+'-extended.json')).write_text(json.dumps(result))
    return result

def grants(count=1_000_000):
    from workspace import tool
    build=tool/'src/build.rs'
    orig=build.read_bytes()
    path=tool/'src/build/capture_grants.rs'
    assert not path.exists()
    try:
        path.write_bytes(Path('oracle/grants.rs').read_bytes())
        build.write_bytes(orig+b'\n#[cfg(test)]\nmod capture_grants;\n')
        os.environ['CAP_GRANT_CASES']=str(count)
        stats=suite('adapted','grants',['exact-apple-tool','--lib','capture_grants::capture_grants','--','--nocapture'])
        assert stats['passed']==1 and not stats['failed']
        raw=(work/'adapted-grants.log').read_text()
        fixed,generated=map(int,re.search(r'CAP_GRANTS=(\d+),(\d+)',raw).groups())
        assert generated==count and fixed==128
        return dict(**stats,comparisons=fixed,generated=generated)
    finally:
        build.write_bytes(orig)
        path.unlink()
