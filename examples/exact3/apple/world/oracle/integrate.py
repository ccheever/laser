from native import prepare
import re
def exercise(tree,work,run):
    dst=tree('integrated')
    prepare(dst,work)
    results={}
    for pkg in ["chronobounce","exact-apple-world"]:
        log=run('cargo','test','--offline','--locked','-p',pkg,'--no-fail-fast','--','--test-threads=1',cwd=dst/'game')
        tests=re.findall(r'^test (\S+) \.\.\. ok$',log,re.M)
        assert tests and len(tests)==sum(map(int,re.findall(r'test result: ok\. (\d+) passed',log)))
        if pkg=='chronobounce': assert 'apple_world_mounts_and_handles_fire_rewind_and_reset' in tests
        print(pkg,len(tests),flush=True)
        results[pkg]=dict(passed=len(tests),tests=tests)
    return results
