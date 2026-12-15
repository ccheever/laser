from index import s
import subprocess,os
from pathlib import Path
src=(s/'collection.lsrk').read_text()+'\n'+Path('oracle/owner.lsrk').read_text()+'\n'+Path('oracle/audit.lsrk').read_text()+'\n'+Path('oracle/witness.lsrk').read_text()
src+='\n'+Path('bulk.lsrk').read_text()
for guard in sorted(Path('oracle/guards').glob('*.lsrk')):
    assert Path(guard.name).is_file()
    src+='\n'+guard.read_text()
def run(stem,body):
    p=s/(stem+'.lsrk')
    p.write_text(body)
    result=subprocess.run([os.environ['LASER'],'test',p],capture_output=True,text=True)
    log=result.stdout+result.stderr
    (s/(stem+'.log')).write_text(log)
    print(log.splitlines()[-1],flush=True)
    return result.returncode,log
ok,log=run('owner',src)
from suites import verify
assert not ok and verify('owner')
for i,(old,new,test) in enumerate([
    ('if h[1]==0: h[1]=as_u64(code)','h[1]=as_u64(code)','keeps_first_error'),
    ('if projected and not ca_reserve_map','rows=a\n\tif projected and not ca_reserve_map','does_not_publish_primary')
]):
    assert src.count(old)==1
    bad,log=run('owner_fault'+str(i),src.replace(old,new))
    assert bad and 'FAIL test_ca_lease_failure_'+test+':' in log
