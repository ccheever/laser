"""Exercise the outer owner in a second overlay using the full native graph."""
from pathlib import Path
import os,subprocess,shutil,sys
import check as c
from fixture import indexed
from adapter.install import install,replace

def prepare(tree,work):
    dest=work/'owner-fixture'
    indexed(tree,dest)
    graph=work/'runtime'
    for name in ['abi/digest.rs','libdigest.a']:
        shutil.copy(work/name,graph/name)
    install(dest,graph)
    path=dest/'loop/src/hourly.rs'
    path.write_text(replace(path.read_text(),'hourly_on',Path('oracle/adapter/hourly.rs').read_text()))
    return dest

def run(tree,work):
    dest=prepare(tree,work)
    cmd=c.cargo+['tests::subset::','hourly::tier_tests::a_run_takes_only_its_tier_and_records_it',
                 'hourly::tier_tests::each_tier_selects_its_rows','--test-threads=1']
    calls=work/'owner.tsv'
    calls.write_text('')
    env=dict(os.environ,CARGO_TARGET_DIR=str(work/'owner-target'),LO_DISPATCH_LOG=str(calls),EXACT_HOURLY_WORKERS='2',EXACT_HOURLY_TEST_THREADS='1',CARGO_PROFILE_TEST_DEBUG='0')
    log=work/'extended.log'
    with log.open('w') as f:
        p=subprocess.run(cmd,cwd=dest,env=env,stdout=f,stderr=subprocess.STDOUT)
    assert not p.returncode and '\thourly\n' in calls.read_text(),log.read_text()[-2500:]
    return dict(command=' '.join(cmd),calls=calls.read_text().count('\thourly\n'))
if __name__=='__main__': print(run(Path(os.environ['RUST_TREE']),c.work))
