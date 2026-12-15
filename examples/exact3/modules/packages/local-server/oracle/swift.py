"""Run the dependent's ignored hourly case with its integrated test binary."""
def swift_check():
    if not shutil.which('xcrun'):
        return dict(skipped='xcrun unavailable')
    run('xcrun','--find','swiftc')
    log=(work/'exact-pkg-auth-session.log').read_text()
    exe=re.search(r'Running unittests src/lib.rs \((.+)\)',log)[1]
    exe=work/'tree'/exe
    name='tests::swift_adapter_refuses_userinfo_auth_urls'
    cache=work/'swift-cache'
    cache.mkdir(exist_ok=True)
    saved=env.copy()
    try:
        env.update(TMPDIR=str(cache),CLANG_MODULE_CACHE_PATH=str(cache/'clang'),
                   SWIFT_MODULECACHE_PATH=str(cache/'swift'))
        output=run(exe,'--ignored','--exact',name)
        assert '1 passed' in output and name+' ... ok' in output,output
        return dict(test=name,passed=1)
    finally:
        env.clear()
        env.update(saved)
