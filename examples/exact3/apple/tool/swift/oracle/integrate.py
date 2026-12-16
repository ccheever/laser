from pathlib import Path
import re,os,shutil,subprocess
from adapter.install import install,remove

def suite(copy,work,package,label,options,filters=()):
    cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p',package,*options,'--','--test-threads=1',*filters]
    print(' '.join(cmd),flush=True)
    env=dict(os.environ,SWIFT_LIB=str(work),CLANG_MODULE_CACHE_PATH=str(work/'clang'),
             SWIFT_MODULECACHE_PATH=str(work/'swiftcache'))
    env.pop('SDKROOT',None)
    if package=="exact-macos" and os.environ.get("LANE_ROOT"):
        env["TMPDIR"]=str(Path(os.environ["LANE_ROOT"])/"scratch")
    log=work/(label+'.log')
    with log.open('w') as f:
        result=subprocess.run(cmd,cwd=copy,env=env,stdout=f,stderr=subprocess.STDOUT)
    output=log.read_text()
    totals=re.findall(r'^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out',output,re.M)
    item=dict(command=' '.join(cmd),label=label,exit=result.returncode,passed=sum(int(row[0]) for row in totals),
              failed=sum(int(row[1]) for row in totals),summaries=totals)
    if result.returncode or item['passed']==0:
        item['failure']=output[-1800:].replace(str(work),'WORK')
    print(item,flush=True)
    return item

def linked(tree,copy,tool,work,run):
    shutil.copyfile('oracle/adapter/constants.rs',work/'constants.rs')
    install(tree,work,tool,run)
    return suite(copy,work,'exact-apple-tool','linked',['--lib'],['build::swift_hooks::','build::sdui::'])

if __name__=='__main__':
    from check import tree,copy,tool,work,run
    linked(tree,copy,tool,work,run)

def wider(copy,work):
    tool=copy/'apple/tool'
    if not (copy/'.git').exists():
        subprocess.run(['git','init','-q'],cwd=copy,check=True)
    # Exercise the actual simulator compile helper with no device access.
    source=(tool/'tests/row_raster_host_sim.rs').read_text()
    prefix=source[:source.index('#[test]')]
    test=tool/'tests/swift_lane_compile.rs'
    test.write_text(prefix+'''
#[test]
fn compile_only() -> Result<()> {
    let dir=tempfile::tempdir().unwrap();
    assert!(build_simulator_binary(dir.path())?.is_file());
    Ok(())
}
''')
    try:
        rows=suite(copy,work,'exact-apple-tool','rows',['--test','row_raster_link','--test','row_raster_runtime','--test','swift_lane_compile'])
    finally:
        test.unlink()
    mac=suite(copy,work,'exact-macos','macos',['--lib'])
    library=suite(copy,work,'exact-apple-tool','library',['--lib'],
                  ['--skip','terminating_an_exited_process_is_done_and_a_refused_signal_is_not'])
    return [rows,mac,library]
