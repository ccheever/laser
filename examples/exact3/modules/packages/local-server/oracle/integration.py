def integrate():
    dest=mirror()
    rel=Path('modules/packages/local-server')
    base=dest/rel
    ref=tree/rel
    def install():
        for src in sorted((root/'oracle/adapter').glob('*.rs')):
            contents=src.read_text()
            if src.name=='wake.rs':
                original=(ref/'src/wake.rs').read_text()
                contents+='\n'+original[original.index('#[cfg(all(test,'):]
            (base/'src'/src.name).write_text(contents)
        (base/'build.rs').write_text(f'''fn main(){{
        println!("cargo:rustc-link-search=native={work}");
        println!("cargo:rustc-link-lib=static=local");
        println!("cargo:rustc-env=K_BINDINGS={work}/abi/local.rs");
        println!("cargo:rerun-if-changed={work}/liblocal.a");
        }}''')
    def tests(package):
        log=run('cargo','test','--offline','--locked','-p',package,'--','--test-threads=2',cwd=dest)
        (work/(package+'.log')).write_text(log)
        counts=re.findall(r'test result: ok. (\d+) passed; 0 failed; (\d+) ignored',log)
        assert counts and int(counts[0][0])>0
        result=dict(passed=sum(int(x) for x,y in counts),ignored=sum(int(y) for x,y in counts))
        print(package,result,flush=True)
        return result
    try:
        install()
        for p in list((ref/'src').glob('*tests.rs'))+list((ref/'tests').glob('*.rs')):
            assert p.read_bytes()==(base/p.relative_to(ref)).read_bytes()
        return {name:tests(name) for name in [pkg,'exact-pkg-auth-session']}
    finally:
        for p in (root/'oracle/adapter').glob('*.rs'):
            shutil.copyfile(ref/'src'/p.name,base/'src'/p.name)
        (base/'build.rs').unlink(missing_ok=True)
