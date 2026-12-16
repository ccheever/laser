phase='rung3'
dest=stage(work/'integration')
adapter=Path('oracle/adapter')
header='mod k {include!(env!("K_ABI"));}\n'
header+=Path(__file__).with_name("fragments.rs").read_text()
link_library(dest,'bridge' if short=='ja' else short)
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
exec(Path(__file__).with_name("bypass.py").read_text())
