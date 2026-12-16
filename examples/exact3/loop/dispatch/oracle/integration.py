from pathlib import Path
import os,sys,subprocess,re,shutil,json,collections
from fixture import indexed
from adapter.install import install

filters=['hourly::tier_tests::','hourly::platform_tests::','hourly::regressions_tests::','hourly::subset::','tests::subset::','tests::followup::','a_record_from_before_the_browser_pool_reads','missing_processor_queries_are_refused','--skip','hourly::regressions_tests::cargo_admission::','--test-threads=1']
files=['hourly/tier_tests.rs','hourly/platform_tests.rs','hourly/regressions_tests.rs','tests/subset.rs','tests/followup.rs']

def suite(tree,work,adapter,existing=False):
    dest=work/'integrated'
    if not existing: indexed(tree,dest)
    kind='adapter' if adapter else 'stock'
    if adapter: install(dest,work)
    for path in files:
        assert (tree/'loop/src'/path).read_bytes()==(dest/'loop/src'/path).read_bytes()
    calls=work/'calls.tsv'
    calls.write_text('')
    cmd=['cargo','test','--locked','--offline','-p','exact-loop','--lib','--']+filters
    env=dict(os.environ,EXACT_HOURLY_WORKERS='2',EXACT_HOURLY_TEST_THREADS='1',CARGO_PROFILE_TEST_DEBUG='0')
    if adapter: env['LO_DISPATCH_LOG']=str(calls)
    log=work/(kind+'.log')
    with log.open('w') as stream:
        result=subprocess.run(cmd,cwd=dest,env=env,stdout=stream,stderr=subprocess.STDOUT)
    text=log.read_text()
    if 'test result:' not in text: raise RuntimeError(text[-2600:])
    groups=collections.defaultdict(list)
    for name,status in re.findall(r'^test (\S+) \.\.\. (ok|FAILED|ignored)',text,re.M):
        groups[status].append(name)
    assert len(groups['ok'])>0 and bool(result.returncode)==bool(groups['FAILED'])
    data=dict(command=' '.join(cmd),cases=groups,exit=result.returncode)
    if adapter:
        hits=collections.defaultdict(set)
        for line in calls.read_text().splitlines():
            name,op=line.split('\t')
            hits[name].add(op)
        data['calls']={k:sorted(v) for k,v in hits.items()}
        assert {'commands','closure','limits','select','worker','browser','stem'} <= set().union(*hits.values())
    (work/(kind+'.json')).write_text(json.dumps(data,indent=2))
    return data

if __name__=='__main__':
    work=Path(os.environ['CARGO_TARGET_DIR'])/'dispatch'
    suite(Path(os.environ['RUST_TREE']),work,True,True)
