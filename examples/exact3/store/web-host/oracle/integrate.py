import shutil, re
from common import env, root, work, run, libraries

def build_tests(libs):
    run('rustc','--edition=2021','--crate-type=rlib','--crate-name=kbridge','-O','abi/host.rs')
    for path in sorted((root/'oracle/adapter').glob('*.rs')):
        shutil.copy(path,work/'store/web-host/src')
    for package,exe in [('web-host','web_tests'),('reader','reader_tests')]:
        env["CARGO_MANIFEST_DIR"]=str(work/"store"/package)
        run('rustc',*libs,'--test',f'store/{package}/src/lib.rs','--extern','kbridge=libkbridge.rlib','-L.','-lstatic=wh','-o',exe)

def suite(exe,ignored=False):
    args=['./'+exe,'--test-threads=2']
    if ignored:args+=['--ignored']
    data=run(*args)
    (work/(exe+('_hourly' if ignored else '')+'.log')).write_text(data)
    line=re.search(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored',data)
    print(line.group(),flush=True)
    assert int(line[1])>0
    return dict(passed=int(line[1]),ignored=int(line[2]))
