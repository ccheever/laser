from native import prepare
import re,os,subprocess
from pathlib import Path

def exercise(tree,work,run):
    dst=tree('integrated')
    prepare(dst,work)
    results={}
    src=Path(os.environ['RUST_TREE'])
    for name in ('apple/world/tests','game/fixtures/chronobounce'):
        for path in (src/name).rglob('*.rs'):
            assert path.read_bytes()==(dst/path.relative_to(src)).read_bytes()
    for name in ('hosted_tests','store','host','ffi'):
        path=Path('apple/world/src')/(name+'.rs')
        raw=(src/path).read_text()
        start=raw.rfind('\n#[cfg(test)]\nmod tests {')
        if name=='host': start=raw.rfind('\n    #[cfg(test)]\n    mod tests {')
        if name=='hosted_tests':start=0
        assert start>=0 and (dst/path).read_text().endswith(raw[start:]),name
    for pkg in ['chronobounce','exact-apple-world']:
        try:
            log=run('cargo','test','--offline','--locked','-p',pkg,'--no-fail-fast','--','--test-threads=1',cwd=dst/'game')
            ok=True
        except subprocess.CalledProcessError as e:
            log=e.output+'\n'+e.stderr
            ok=False
        tests=re.findall(r'^test (\S+) \.\.\. ok$',log,re.M)
        failed=re.findall(r'^test (\S+) \.\.\. FAILED$',log,re.M)
        assert len(tests)==sum(map(int,re.findall(r'test result: \w+\. (\d+) passed',log)))
        if pkg=='chronobounce' and ok: assert 'apple_world_mounts_and_handles_fire_rewind_and_reset' in tests
        print(pkg,len(tests),'passed',failed,flush=True)
        (work/(pkg+'.log')).write_text(log)
        results[pkg]=dict(ok=ok and bool(tests),passed=len(tests),tests=tests,failed=failed,
            diagnostics=[line.replace(str(work),'$WORK') for line in log.splitlines() if 'panicked at' in line or line.startswith(('M4:', 'error:','error['))])
    return results
