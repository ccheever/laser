"""Exercise the two lead adapters together using one native library."""
import os
from pathlib import Path
import re
import shutil
import sys


def combined(run, work, folder, cases):
    root = Path.cwd()
    dest = work/'joint-adapter'
    run([sys.executable,'-B','oracle/assemble.py',dest,folder],cwd=root/'units')
    shutil.copy('oracle/adapter/pack.rs',dest/'loop/src/hourly')
    shutil.copy(folder/'abi/schedule.rs',folder/'abi/admission.rs')
    # The scheduler installer expects the standalone archive's name.
    if not (folder/'libschedule.a').exists():
        (folder/'libschedule.a').symlink_to('libloop.a')
    run([sys.executable,'-B','oracle/adapter/install.py',dest,folder,'abi'])
    for name in ['hourly/schedule_tests.rs','hourly/pool_tests.rs',
                 'units/trigger_paths_tests.rs','units/reader_tests.rs',
                 'units/census_tests.rs','table_tests.rs']:
        f=Path('loop/src')/name
        assert (dest/f).read_bytes()==(Path(os.environ['RUST_TREE'])/f).read_bytes(),f
    trace=work/'joint-adapter.tsv'
    trace.write_text('')
    env=dict(os.environ,CARGO_TARGET_DIR=str(work/'targets/joint'),CARGO_PROFILE_TEST_DEBUG='0',
             LOOP_LOG=str(trace))
    if os.environ.get('LOOP_FIXTURE_DIR'):
        env['TMPDIR']=str(Path(os.environ['LOOP_FIXTURE_DIR']).resolve(strict=True))
    args=['cargo','test','--offline','--locked','-p','exact-loop','--lib',
          '--','--exact',*sorted(cases),'--test-threads=1']
    output=run(args,cwd=dest,env=env)
    names=re.findall(r'^test (\S+) \.\.\. ok$',output,re.M)
    assert sorted(names)==sorted(cases),(names,cases)
    calls=[s.split('\t')[-1] for s in trace.read_text().splitlines()]
    assert 'next' in calls and 'dependencies' in calls
    binary=dest/re.search(r'Running unittests src/lib.rs \((.+)\)',output)[1]
    contract='hourly::schedule::loop_adapter_contract'
    trigger,=[case for case in cases if '::blocking_trigger_paths::' in case]
    refused=[]
    for key,value,case in [('LOOP_BYPASS','next_counted',contract),
                            ('LOOP_UNIT_BYPASS','trigger_step',trigger)]:
        log=run([binary,'--exact',case],cwd=dest,env={**env,key:value},reject=True)
        assert f'test {case} ... FAILED' in log
        refused.append(f'{key}={value} exact_loop_tests --exact {case}')
    return dict(command=' '.join(args),passed=len(names),cases=names,contracts=2,
                next_calls=calls.count('next'),dependency_calls=calls.count('dependencies'),
                bypasses_rejected=refused,claimed=False)
