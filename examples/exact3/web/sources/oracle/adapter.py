from pathlib import Path
import os, shutil, re

def shadow(root, work):
    # Resolve relative paths for include_str! without touching the oracle.
    dest=work/'tree'
    for folder,exclude in [('.', 'web'),('web','src'),('web/src',None)]:
        parent=dest/folder
        parent.mkdir(exist_ok=True,parents=True)
        for p in (root/folder).iterdir():
            if p.name in (exclude,'target','.git','sources_pages.rs','sources.rs') and (folder=='web/src' or p.name==exclude or p.name in ('.git','target')): continue
            out=parent/p.name
            if not out.is_symlink(): out.symlink_to(p)
    folder=dest/'web/src'
    shutil.copyfile('oracle/adapter/pages.rs',folder/'sources_pages.rs')
    code=(root/'web/src/sources.rs').read_text()
    adapter=Path('oracle/adapter/source.rs').read_text()
    for name in re.findall(r'^pub\(crate\) fn (\w+)\b',adapter,re.M):
        code,count=re.subn(r'^pub\(crate\) fn '+name+r'\b.*?^\}', '',code,flags=re.M|re.S)
        assert count==1,name
    (folder/'sources.rs').write_text(code+'\n'+adapter)

def integrate(root,work,run,stage):
    shadow(root,work)
    run('rustc','--edition=2021','--crate-name','web_sources_abi','--crate-type=rlib',
        work/'websources.rs','-L',work,'-lstatic=websources','-o',work/'libweb_sources_abi.rlib')
    cfg=dict(os.environ,WEB_SOURCES_BUILD=str(work),
             RUSTC_WRAPPER=str(Path('oracle/adapter/wrapper.py').resolve()))
    commands=[
        ['-p','exact-static-web','--lib','--','resource::sources::','--include-ignored'],
        ['-p','exact-static-web','--test','sources','--test','sources-requests','--test','sources-status','--','--include-ignored'],
        ['-p','exact-session-web']]
    stage['passes']=[]
    for args in commands:
        out=run('cargo','test','--offline','--locked','--config',
                'profile.test.package.exact-static-web.codegen-units=31',*args,cwd=root,env=cfg)
        counts=re.findall(r'test result: ok. (\d+) passed',out)
        assert sum(map(int,counts))>0
        stage['passes'].append(sum(map(int,counts)))
        print('passed',stage['passes'][-1],flush=True)
