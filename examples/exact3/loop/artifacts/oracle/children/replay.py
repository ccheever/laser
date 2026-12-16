"""Repeat child fixtures with the observation destination restored."""
import json,os,re,subprocess
from pathlib import Path

work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'artifacts'
root=work/'integrated/loop'
match=re.search(r'Running unittests src/lib.rs \((.*)\)',(work/'adapted.log').read_text())
exe=(root/match.group(1)).resolve()
assert exe.is_relative_to((work/'adapted').resolve()) and exe.name.startswith('exact_loop-')
marker=work/'child.tsv'
def test(name,env,valid):
    name='hourly::artifact_tests::'+name
    marker.write_text('')
    settings={k:os.environ[k] for k in ('HOME','PATH','TMPDIR','DEVELOPER_DIR','CARGO_HOME','RUSTUP_HOME') if k in os.environ}
    settings.update(CARGO_NET_OFFLINE='true',CARGO_INCREMENTAL='0',CARGO_BUILD_JOBS=os.environ['CARGO_BUILD_JOBS'],
                    CARGO_CACHE_AUTO_CLEAN_FREQUENCY='never',RUSTUP_AUTO_INSTALL='0',ART_REACHED=str(marker))
    settings.update(env)
    p=subprocess.run([exe,'--exact',name,'--nocapture'],cwd=root,env=settings,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    assert p.returncode==(0 if valid else 101),p.stdout[-1000:]
    if valid:
        assert '1 passed' in p.stdout
    else:
        assert '1 failed' in p.stdout and 'EXACT_HOURLY_WORKERS' in p.stdout,p.stdout[-600:]
    seen=sorted({line.split('\t')[1] for line in marker.read_text().splitlines() if line.startswith(name+'\t')})
    if valid: assert seen,name
    return dict(case=name,environment=env,success=valid,entries=seen)

results=[test('artifacts_restore_toolchain_selection_without_parent_rustup',dict(EXACT_LOOP_TOOLCHAIN_CHILD='1'),True)]
for workers in ['2','0','wrong']:
    env=dict(EXACT_LOOP_WORKER_SETTING_CHILD='1',EXACT_HOURLY_WORKERS=workers)
    if workers=='2': env['EXACT_HOURLY_TEST_THREADS']='1'
    results.append(test('worker_and_test_thread_settings_reach_the_real_record',env,workers=='2'))
log=Path('evidence.json')
e=json.loads(log.read_text())
e['rung3']['child_observations']=dict(command='python3 -B oracle/children/replay.py',cases=results)
log.write_text(json.dumps(e,indent=2)+'\n')
print('Child entries', [len(r['entries']) for r in results])
