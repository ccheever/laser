"""Use the lead's units adapter on original cases that return before dispatch."""
import json,os,re,subprocess,sys
from pathlib import Path

cases={
    'hourly::platform_tests::a_linux_row_needs_its_own_processor_budget':'settings',
    'hourly::platform_tests::publisher_and_reader_need_the_same_hourly_platform':'resources',
    'hourly::tier_tests::a_blocking_daily_unit_is_refused':'definition',
}

def exercise():
    root=Path.cwd()
    parent=root.parent/'units'
    os.chdir(parent)
    sys.path.insert(0,str(parent/'oracle'))
    import check as u
    work=Path(os.environ['CARGO_TARGET_DIR'])/'dispatch'
    dest=work/'unit-fixture'
    graph=work/'unit-graph'
    graph.mkdir(exist_ok=True)
    builds=u.build(graph)
    print('units graph',builds,flush=True)
    u.driver.prepare_adapter(u.tree,dest)
    u.fixture.link(dest,graph)
    for filename in ('platform_tests.rs','tier_tests.rs'):
        rel=Path('loop/src/hourly')/filename
        assert (dest/rel).read_bytes()==(u.tree/rel).read_bytes()
    cmd=['cargo','test','--locked','--offline','-p','exact-loop','--lib','--',*cases,'--test-threads=1']
    env=dict(os.environ,CARGO_TARGET_DIR=str(work/'oracle-target'),CARGO_PROFILE_TEST_DEBUG='0')
    log=work/'catalog-cases.log'
    with log.open('w') as f:
        p=subprocess.run(cmd,cwd=dest,env=env,stdout=f,stderr=subprocess.STDOUT)
    s=log.read_text()
    seen=set(re.findall(r'^test (\S+) \.\.\. ok$',s,re.M))
    assert not p.returncode and seen==cases.keys(),s[-1400:]
    binary=dest/re.search(r'Running unittests src/lib.rs \((.*)\)',s)[1]
    denied={}
    for name,op in cases.items():
        r=subprocess.run([binary,name,'--exact','--test-threads=1'],cwd=dest/'loop',env=dict(env,LOOP_UNIT_BYPASS=op),
                         text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
        assert r.returncode and 'test '+name+' ... FAILED' in r.stdout and '0 passed; 1 failed' in r.stdout,r.stdout[-900:]
        denied[name]=op
        print(name,op,'refused',flush=True)
    data=dict(command=' '.join(cmd),builds=builds,passed=sorted(seen),refused=denied)
    (root/'oracle/catalog-cases.json').write_text(json.dumps(data,indent=2)+'\n')
if __name__=='__main__': exercise()
