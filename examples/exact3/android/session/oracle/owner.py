from pathlib import Path
import os,tempfile,subprocess
def owner(run,work):
    run(os.environ['LASER'],'build','native/app.lsrk','--owner','AndroidPlan','--release','--lean','--emit-abi',work/'appabi','--static-lib',work/'libapp.a')
    os.environ['ANDROID_OWNER']=str(work/'appabi/app.rs')
    run('rustc','--edition=2021','oracle/owner.rs','-L',work,'-lstatic=app','-o',work/'owner')
    limited=work/'limited.lsrk'
    limited.write_text(Path('native/app.lsrk').read_text().replace('arena_new(0)','arena_new(1024)'))
    run(os.environ['LASER'],'build',limited,'--owner','AndroidPlan','--release','--lean','--emit-abi',work/'limitabi','--static-lib',work/'liblimited.a')
    os.environ['ANDROID_LIMITED']=str(work/'limitabi/limited.rs')
    run('rustc','--edition=2021','oracle/limited.rs','-L',work,'-lstatic=limited','-o',work/'limited')
    assert run(work/'limited').strip()=='owner refusal and retry passed'
    return run(work/'owner').strip()
if __name__=='__main__':
    with tempfile.TemporaryDirectory() as path:
        assert owner(lambda *cmd:subprocess.check_output(cmd,text=True,timeout=8 if str(cmd[0]).endswith("/limited") else 120),Path(path))=='owner lifecycle passed'
