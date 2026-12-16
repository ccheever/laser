from pathlib import Path
import os,re,subprocess,json,shutil,platform
work=Path(os.environ['WINDOWS_WORK']).resolve()
tree=work/'exact3'
tool=tree/'apple/tool'
root=Path.cwd()
home=work/'home'
home.mkdir(exist_ok=True)
env=dict(os.environ, CARGO_HOME=os.environ.get('CARGO_HOME',str(Path.home()/'.cargo')),
         RUSTUP_HOME=os.environ.get('RUSTUP_HOME',str(Path.home()/'.rustup')), HOME=str(home),
         CLANG_MODULE_CACHE_PATH=str(home/'clang'),SWIFT_MODULECACHE_PATH=str(home/'swift'),
         TMPDIR=str(work.parent.parent),CARGO_NET_OFFLINE='true')
def suite(mode,name,package,flags):
    cmd=['cargo','test','--offline','--locked','-p',package,*flags,'--','--test-threads=1']
    if name=='library':
        cmd+=['--skip','terminating_an_exited_process_is_done_and_a_refused_signal_is_not']
    log=work/(mode+'-'+name+'.log')
    print(mode,' '.join(cmd),flush=True)
    with log.open('w') as f:
        code=subprocess.call(cmd,cwd=tree,env=env,stdout=f,stderr=subprocess.STDOUT)
    output=log.read_text()
    counts=re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored; \d+ measured; (\d+) filtered out',output)
    if flags: counts=counts[-1:]
    record=dict(cmd=' '.join(cmd),exit=code,suites=len(counts),
                failures=re.findall(r'^test (\S+) \.\.\. FAILED',output,re.M))
    for i,key in enumerate(['passed','failed','ignored','filtered']):
        record[key]=sum(int(c[i]) for c in counts)
    if code or not counts:
        record['output']=output[-2400:].replace(str(work),'$WINDOWS_WORK')
    print({k:v for k,v in record.items() if k!='output'},flush=True)
    return record

def tests(mode):
    tasks=[('library','exact-apple-tool',['--lib']),('dependent','exact-macos',[])]
    if platform.system()=='Darwin':
        tasks.extend((name,'exact-apple-tool',['--test',name]) for name in ('motion_ios','scroll_edge'))
    result={}
    for name,pkg,flags in tasks:
        result[name]=suite(mode,name,pkg,flags)
        (work/(mode+'.json')).write_text(json.dumps(result,indent=2))
    return result
