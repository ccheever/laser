"""Exercise the outer owner in a second overlay using the full native graph."""
from pathlib import Path
import os,subprocess,shutil,sys
import check as c
from fixture import indexed
from adapter.install import install,replace

def prepare(tree,work,combined):
    dest=work/'owner-fixture'
    indexed(tree,dest)
    if combined:
        from adapter.full import full
        full(dest,work)
        return dest
    graph=work/'records'
    for name in ['abi/digest.rs','libdigest.a']:
        shutil.copy(work/name,graph/name)
    install(dest,graph)
    path=dest/'loop/src/hourly.rs'
    path.write_text(replace(path.read_text(),'hourly_on',Path('oracle/adapter/hourly.rs').read_text()))
    return dest

def extended_filters():
    return ['tests::subset::','hourly::tier_tests::a_run_takes_only_its_tier_and_records_it',
                 'hourly::tier_tests::each_tier_selects_its_rows','--test-threads=1']

def run(tree,work,combined=False):
    dest=prepare(tree,work,combined)
    label="combined" if combined else "extended"
    cmd=c.cargo+extended_filters()
    calls=work/('combined.tsv' if combined else 'owner.tsv')
    calls.write_text('')
    env=dict(os.environ,CARGO_TARGET_DIR=str(work/'owner-target'),LO_DISPATCH_LOG=str(calls),EXACT_HOURLY_WORKERS='2',EXACT_HOURLY_TEST_THREADS='1',CARGO_PROFILE_TEST_DEBUG='0')
    log=work/(label+'.log')
    with log.open('w') as f:
        p=subprocess.run(cmd,cwd=dest,env=env,stdout=f,stderr=subprocess.STDOUT)
    assert 'test result:' in log.read_text() and '\thourly\n' in calls.read_text(),log.read_text()[-2500:]
    return dict(command=' '.join(cmd),calls=calls.read_text().count('\thourly\n'))
if __name__=='__main__': print(run(Path(os.environ['RUST_TREE']),c.work,c.mode=='combined'))

def live(work):
    log=work/'live.log'
    calls=work/'live.tsv'
    calls.write_text('')
    cmd=c.cargo+['tests::followup::declared_unavailable_exit_is_skipped_and_other_nonzero_exits_fail','--test-threads=1']
    dest=work/'owner-fixture'
    env=dict(os.environ,CARGO_TARGET_DIR=str(work/'owner-target'),LO_DISPATCH_LOG=str(calls),EXACT_HOURLY_WORKERS='2',EXACT_HOURLY_TEST_THREADS='1',CARGO_PROFILE_TEST_DEBUG='0')
    with log.open('w') as stream:
        p=subprocess.run(cmd,cwd=dest,env=env,stdout=stream,stderr=subprocess.STDOUT)
    assert 'test result:' in log.read_text() and '\ttargets\n' in calls.read_text(),log.read_text()[-1500:]
    return ' '.join(cmd)
