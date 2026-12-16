import json,os,resource,subprocess,sys
from pathlib import Path
def bench(run,work,laser):
    rust=os.environ['RUST_TREE']
    messages=run('cargo','build','--offline','--locked','--release','-p','exact-android-session','--message-format=json',cwd=rust)
    libs={}
    dirs=set()
    for item in map(json.loads,messages.splitlines()):
        for name in item.get('filenames',[]):
            dirs.add(Path(name).parent)
            if name.endswith('.rlib'): libs[item['target']['name']]=name
    flags=[]
    for d in sorted(dirs):flags+=['-L','dependency='+str(d)]
    for name in ['exact_android_session','exact_vector']:flags+=['--extern',name+'='+libs[name]]
    run(laser,'build','scrub.lsrk','--lean','--release','--emit-abi',work/'abi','--static-lib',work/'libscrub.a')
    os.environ['K_BINDINGS']=str(work/'abi/scrub.rs')
    exe=work/'bench'
    run('rustc','--edition','2021','-C','opt-level=3','-C','panic=abort',*flags,'-L',work,'-lstatic=scrub','oracle/bench.rs','-o',exe)
    p=subprocess.Popen([exe],stdout=subprocess.PIPE,text=True)
    output=p.stdout.read()
    _,status,usage=os.wait4(p.pid,0)
    p.returncode=os.waitstatus_to_exitcode(status)
    assert p.returncode==0 and output
    print(output,'combined peak RSS KiB',usage.ru_maxrss//(1024 if sys.platform=='darwin' else 1))
