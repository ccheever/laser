from pathlib import Path
import os, shutil, re

def shadow(root, work):
    # Resolve relative paths for include_str! without touching the oracle.
    dest=work/'tree'
    for folder,exclude in [('.', 'web'),('web','src'),('web/src',None)]:
        parent=dest/folder
        parent.mkdir(exist_ok=True,parents=True)
        for p in (root/folder).iterdir():
            if p.name in (exclude,'target','.git'): continue
            if folder=='web/src' and p.name in ('sources_pages.rs','sources.rs'): continue
            out=parent/p.name
            if not out.is_symlink(): out.symlink_to(p)
    folder=dest/'web/src'
    shutil.copyfile('oracle/adapter/pages.rs',folder/'sources_pages.rs')
    code=(root/'web/src/sources.rs').read_text()
    adapter=Path('oracle/adapter/source.rs').read_text()
    # Only declarations, sibling modules and original test blocks survive.
    def between(first,last):
        start=code.index(first)
        return code[start:code.index(last,start)]
    declarations=[
        code[:code.index('/// A fixed view')],
        between('#[derive(Clone, Copy, Debug, PartialEq)]','pub(crate) const fn form'),
        between('#[cfg(test)]\n#[path = "sources_tests.rs"]','pub(crate) fn carrier'),
        between('#[cfg(test)]\nmod request_tests','pub(crate) fn gates'),
        code[code.index('const VIEWPORT_PLACEHOLDER_REFUSAL:'):code.index('pub(crate) fn viewport_placeholder')],
        code[code.index('#[cfg(test)]\nmod viewport_tests'):],
    ]
    declarations+=re.findall(r'^pub\(crate\) const (?:GATES_END|REQUEST_HELPERS): .*$',code,re.M)
    code='\n'.join(declarations)
    assert 'fn wire(' not in code and 'fn request(' not in code
    (folder/'sources.rs').write_text(code+'\n'+adapter+Path('oracle/adapter/input.rs').read_text())

def integrate(root,work,run,stage):
    shadow(root,work)
    run('rustc','--edition=2021','--crate-name','web_sources_abi','--crate-type=rlib',
        work/'websources.rs','-L',work,'-lstatic=websources','-o',work/'libweb_sources_abi.rlib')
    cfg=dict(os.environ,WEB_SOURCES_BUILD=str(work),RUST_TEST_THREADS='2',RUSTDOCFLAGS='-L '+str(work),
             RUSTC_WRAPPER=str(Path('oracle/adapter/wrapper.py').resolve()))
    commands=[
        ['-p','exact-static-web','--lib','--','resource::sources::','--include-ignored'],
        ['-p','exact-static-web','--test','sources','--test','sources-requests','--test','sources-status','--','--include-ignored'],
        ['-p','exact-session-web']]
    stage['passes']=[]
    for args in commands:
        out=run('cargo','test','--offline','--locked','--no-fail-fast','--config',
                'profile.test.package.exact-static-web.codegen-units=31',*args,cwd=root,env=cfg)
        counts=re.findall(r'test result: ok. (\d+) passed',out)
        assert sum(map(int,counts))>0
        stage['passes'].append(sum(map(int,counts)))
        print('passed',stage['passes'][-1],flush=True)

def harvest(root,work,run):
    work=work/'original'
    work.mkdir(exist_ok=True)
    shadow(root,work)
    folder=work/'tree/web/src'
    shutil.copyfile(root/'web/src/sources_pages.rs',folder/'sources_pages.rs')
    (folder/'sources.rs').write_text((root/'web/src/sources.rs').read_text()+
        '\n#[cfg(test)] mod source_oracle {\n'+Path('oracle/fixtures.rs').read_text()+
        Path('oracle/adapter/input.rs').read_text()+'\n}\n')
    target=work/'vectors.jsonl'
    target.unlink(missing_ok=True)
    cfg=dict(os.environ,WEB_SOURCES_BUILD=str(work),WEB_SOURCES_VECTORS=str(target),
             RUSTC_WRAPPER=str(Path('oracle/adapter/wrapper.py').resolve()))
    out=run('cargo','test','--offline','--locked','--config',
        'profile.test.package.exact-static-web.codegen-units=30','-p','exact-static-web',
        '--lib','capture_source_vectors',cwd=root,env=cfg)
    assert '1 passed' in out
    return target.read_text()
