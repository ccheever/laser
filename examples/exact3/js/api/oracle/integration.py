phase='rung3'
os.environ["CARGO_TARGET_DIR"] = str(work/"cargo-integration")
dest=stage(work/'integration')
adapter=Path('oracle/adapter')
header='mod k {include!(env!("K_ABI"));}\n'
if Path('owner.lsrk').exists():
    owner={'ja':'JaSession','jc':'JcSession'}[short]
    src=work/'bridge.lsrk'
    src.write_text(host_code+'\n'+Path('owner.lsrk').read_text())
    e['bridge_sha256']=sha(src.read_bytes())
    run(laser,'build',src,'--lean','--release','--owner',owner,'--emit-abi',work,
        '--static-lib',work/'libbridge.a')
    os.environ['K_ABI']=str(work/'bridge.rs')
    lib='bridge'
else:
    lib=short
(dest/'build.rs').write_text('fn main(){println!("cargo:rustc-link-search=native={}",env!("K_LIB"));println!("cargo:rustc-link-lib=static='+lib+'");}\n')
exec((adapter/'install.py').read_text())
dep='exact-js-intl-pack' if short=='jc' else 'exact-js-ibex'
for package in [pkg,dep]:
    more=['--features','intl'] if package=='exact-js-ibex' else []
    print('integrating',package,flush=True)
    results=run('cargo','test','--offline','--locked','--release','--config','profile.release.lto=false','-p',package,*more,cwd=dest)
    counts=re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored',results)
    assert counts and sum(int(x) for x,_ in counts)>0
    e[package]=dict(passed=sum(int(x) for x,_ in counts),ignored=sum(int(y) for _,y in counts))
    print(package,e[package],flush=True)
if short=='ja':
    examples=dest/'examples'
    examples.mkdir(exist_ok=True)
    shutil.copyfile('oracle/session.rs',examples/'session.rs')
    result=run('cargo','run','--offline','--locked','--release','--config','profile.release.lto=false','-p',pkg,'--example','session',cwd=dest)
    assert result.strip()=='session passed'
    e['owner_traces']=1
