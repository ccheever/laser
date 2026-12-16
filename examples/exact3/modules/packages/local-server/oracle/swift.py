"""Run the dependent's ignored hourly case with its integrated test binary."""
def swift_check():
    name='tests::swift_adapter_refuses_userinfo_auth_urls'
    if sys.platform!='darwin':
        reason='macOS-only test on '+sys.platform
        print('SKIP',name,reason,flush=True)
        return dict(test=name,skipped=reason)
    if not shutil.which('xcrun'):
        sys.exit('xcrun required for '+name+' on macOS')
    run('xcrun','--find','swiftc')
    log=(work/'exact-pkg-auth-session.log').read_text()
    exe=re.search(r'Running unittests src/lib.rs \((.+)\)',log)[1]
    exe=work/'tree'/exe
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
