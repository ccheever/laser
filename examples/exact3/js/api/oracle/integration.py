# Supplemental ABI checks use private K operations and committed Rust fixtures.
boundary = Path("oracle/boundaries.lsrk")
if boundary.exists():
    phase="boundaries"
    boundary_text=Path("oracle/helpers.lsrk").read_text()+chr(10)+boundary.read_text()
    program=work/(short+"_boundary.lsrk")
    program.write_text(code+chr(10)+boundary_text)
    info=json.loads(run(laser,"test",program,"--json"))
    assert info["ok"] and info["passed"]==boundary_text.count("pub fn test_")
    assert set(info["arms"])==set(e["arms"])
    wasm=program.with_suffix(".wasm")
    run(laser,"build",program,"--lean","--release","--target=wasm32","--wasm-ld-arg","-z","--wasm-ld-arg","stack-size=1048576","-o",wasm)
    assert int(run("node",Path(__file__).with_name("wasm.js"),wasm).split()[-1])==info["passed"]
    e["extra_cases"]=boundary.read_text().count("pub fn test_")
    e["boundary_sha256"]=sha(boundary.read_bytes())
    print("additional ABI cases",e["extra_cases"],flush=True)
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
if short=='ja':
    examples=dest/'examples'
    examples.mkdir(exist_ok=True)
    shutil.copyfile('oracle/session.rs',examples/'session.rs')
for package in [pkg,dep]:
    more=['--features','intl'] if package=='exact-js-ibex' else []
    print('integrating',package,flush=True)
    results=run('cargo','test','--offline','--locked','--release','--config','profile.release.lto=false','-p',package,*more,cwd=dest)
    counts=re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored',results)
    assert counts and sum(int(x) for x,_ in counts)>0
    e[package]=dict(passed=sum(int(x) for x,_ in counts),ignored=sum(int(y) for _,y in counts))
    print(package,e[package],flush=True)
if short=='ja':
    result=run('cargo','run','--offline','--locked','--release','--config','profile.release.lto=false','-p',pkg,'--example','session',cwd=dest)
    assert result.strip()=='session passed'
    e['owner_traces']=1
    run("python3","oracle/mutate.py","limited")
    e["owner_traces"]+=1
