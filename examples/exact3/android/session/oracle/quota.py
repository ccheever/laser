from pathlib import Path
import os, shutil

def quota(run,work):
    with_quota=work/'quota.lsrk'
    shutil.copyfile('native/span.lsrk',work/'span.lsrk')
    with_quota.write_text(Path('native/packet.lsrk').read_text()
        .replace('arena_new(0)','arena_new(2048)',1).replace('arena_new(0)','arena_new(1024)',1))
    run(os.environ['LASER'],'build',with_quota,'--owner','AndroidPacket','--release','--lean',
        '--emit-abi',work/'quotaabi','--static-lib',work/'libquota.a')
    os.environ['ANDROID_QUOTA']=str(work/'quotaabi/quota.rs')
    run('rustc','--edition=2021','oracle/quota.rs','-L',work,'-lstatic=quota','-o',work/'quota')
    run(work/'quota')

if __name__=='__main__':
    import persistent,subprocess,tempfile
    with tempfile.TemporaryDirectory() as temp:
        def run(*cmd):return subprocess.check_output(cmd,text=True,timeout=60)
        quota(run,Path(temp))
        print(persistent.build(run,Path(temp),'packet',2048))
