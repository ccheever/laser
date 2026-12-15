from pathlib import Path
import json, os, shutil, re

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
            if out.is_symlink() and os.readlink(out)!=str(p): out.unlink()
            if not out.is_symlink(): out.symlink_to(p)
    folder=dest/'web/src'
    shutil.copyfile('oracle/adapter/pages.rs',folder/'sources_pages.rs')
    code=(root/'web/src/sources.rs').read_text()
    from resources import bridge
    adapter=Path('oracle/adapter/source.rs').read_text()+bridge()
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
    code='\n'.join(declarations).replace('use crate::active::events::replace_once;', '')
    code=code.replace('use super::{quote, transactional, Checked};','use super::{quote, Checked};')
    assert 'fn wire(' not in code and 'fn request(' not in code
    (folder/'sources.rs').write_text(code+'\n'+adapter+Path('oracle/adapter/input.rs').read_text()+Path('oracle/limits.rs').read_text())

def dependencies(work,run,stage):
    from plan import projection
    project=work/'planproject.lsrk'
    project.write_text(projection())
    laser=os.environ['LASER']
    run(laser,'build',project,'--release','--lean','--emit-abi',work,'--static-lib',work/'libplanproject.a')
    run(laser,'build',project,'--target=wasm32','--release','--lean','-o',work/'planproject.wasm')
    for target in ['native64','wasm32']:
        v=json.loads(run(laser,'verify',project,'--target='+target,'--lean','--json'))
        assert v['ok'] and v['lean_certify_ok']
        a,t=v['lean_approved_sites'],v['lean_total_sites']
        stage['plan_'+target]=dict(approved=a,residual=t-a)

def bindings(work,run,stage):
    dependencies(work,run,stage)
    bridge=work/'bridge.rs'
    # Observe successful calls at the ABI return site. Skipping a Rust
    # adapter entry cannot manufacture the corresponding K witness.
    def instrument(file):
        source=(work/file).read_text()
        def mark(m):
            return m[1]+'''
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        if let Some(path)=std::env::var_os("WEB_SOURCES_HIT"){
            use std::io::Write;
            let mut f=std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
            f.write_all(format!("{} NAME\\n",std::process::id()).as_bytes()).unwrap();
        }
    });'''.replace("NAME",m[2])
        data,count=re.subn(r'(^pub fn (\w+)\([^\n]+\{\n(?:    .*\n)*?    LaserError::from_status\(st\)\?;)',mark,source,flags=re.M)
        assert count and count==source.count("LaserError::from_status(st)?;")
        return data
    bridge.write_text(instrument("websources.rs")+'\npub mod project {\n'+instrument("planproject.rs")+'\n}')
    run('rustc','--edition=2021','--crate-name','web_sources_abi','--crate-type=rlib',
        bridge,'-L',work,'-lstatic=websources','-lstatic=planproject','-o',work/'libweb_sources_abi.rlib')

def integrate(root,work,run,stage):
    shadow(root,work)
    bindings(work,run,stage)
    cfg=dict(os.environ,WEB_SOURCES_BUILD=str(work),RUST_TEST_THREADS='2',RUSTDOCFLAGS='-L '+str(work),
             RUSTC_WRAPPER=str(Path('oracle/adapter/wrapper.py').resolve()))
    if not cfg.get("CHROME") and not (root/'node_modules/playwright-core').exists():
        cache=Path.home()/'Library/Caches/ms-playwright'
        if cfg.get('PLAYWRIGHT_BROWSERS_PATH'):
            cache=Path(cfg['PLAYWRIGHT_BROWSERS_PATH'])
        shells=sorted(p for c in (cache,Path.home()/'.cache/ms-playwright') for p in c.glob('chromium_headless_shell-*/*/chrome-headless-shell'))
        if not shells and shutil.which('chromium'):
            cfg['CHROME']=shutil.which('chromium')
        if shells:
            cfg['CHROME']=str(shells[-1])
            stage['browser']=shells[-1].parent.parent.name
    if not (root/'node_modules/playwright-core').exists():
        # Expose an existing local module to Bun. Never fetch a package.
        cached=sorted(Path(cfg.get('BUN_INSTALL_CACHE_DIR',Path.home()/'.bun/install/cache')).glob('playwright-core@*/index.js'))
        if cached:
            modules=work/'js-deps'
            modules.mkdir(exist_ok=True)
            link=modules/'playwright-core'
            if link.is_symlink(): link.unlink()
            link.symlink_to(cached[-1].parent)
            cfg['NODE_PATH']=os.pathsep.join(filter(None,[str(modules),cfg.get('NODE_PATH')]))
            stage['playwright']=cached[-1].parent.name
    commands=[
        ['-p','exact-static-web','--lib','--','resource::sources::','--include-ignored','--skip','capture_source_limits'],
        ['-p','exact-static-web','--test','sources','--test','sources-requests','--test','sources-status','--','--include-ignored'],
        ['-p','exact-painted','--test','browser','--','--include-ignored'],
        ['-p','exact-sdui-server'],
        ['-p','exact-static-web','--lib','capture_source_limits']]
    stage['passes']=[]
    stage['suites']=[]
    hits=work/'k-hits.txt'
    cfg['WEB_SOURCES_HIT']=str(hits)
    stage['processes_in_k']=[]
    stage['entries']=[]
    reached=set()
    def witnessed():
        rows=[x.split() for x in hits.read_text().splitlines()] if hits.exists() else []
        entries=sorted({name for pid,name in rows if name.startswith("web_sources_")})
        reached.update(name for pid,name in rows)
        if not entries: raise ValueError("No runtime source K calls")
        return len(set(pid for pid,name in rows)),entries
    hits.unlink(missing_ok=True)
    # Negative control. Stock bodies can pass the same library assertions,
    # but must fail the exact gate used by all the K-backed suites below.
    stock=dict(cfg)
    del stock['RUSTC_WRAPPER']
    out=run('cargo','test','--offline','--locked','--config',
            'profile.test.package.exact-static-web.codegen-units=28',*commands[0],cwd=root,env=stock)
    stage['stock_passed']=sum(map(int,re.findall(r'test result: ok. (\d+) passed',out)))
    assert stage['stock_passed']>0
    try: witnessed()
    except ValueError as error: stage['bypass_refused']=str(error)
    else: raise AssertionError("stock passed the K gate")
    for args in commands:
        hits.unlink(missing_ok=True)
        out=run('cargo','test','--offline','--locked','--no-fail-fast','--config',
                'profile.test.package.exact-static-web.codegen-units=29',*args,cwd=root,env=cfg)
        witnesses,entries=witnessed()
        stage['entries'].append(entries)
        stage['processes_in_k'].append(witnesses)
        assert witnesses>0, 'No runtime K calls in '+str(args)
        counts=re.findall(r'test result: ok. (\d+) passed',out)
        assert sum(map(int,counts))>0
        stage['suites'].extend(re.findall(r'test result: ok\. .*?filtered out',out))
        stage['passes'].append(sum(map(int,counts)))
        print('passed',stage['passes'][-1],flush=True)
    assert stage['passes'][0]==stage['stock_passed']
    stage['passed']=sum(stage['passes'])
    stage['dependencies']=sorted(n for n in reached if not n.startswith('web_sources_'))
    required={'cp_orders','pa_placeholder','plan_code_decode','plan_code_project',
              'web_sources_wire_step','web_sources_member_step','web_sources_page_step',
              'web_sources_request','web_sources_decode','web_sources_placeholder'}
    declared={name for path in Path('.').glob('*.lsrk')
              for name in re.findall(r'^pub fn (web_sources_\w+)\(',path.read_text(),re.M)}
    # expand exposes a private template helper to the differential driver.
    # has_record is normally entered inside K through records.
    required.update(declared-{'web_sources_expand','web_sources_has_record'})
    stage['public_entries']=len(declared)
    stage['linked_entries']=sorted(declared & reached)
    if required-reached: raise ValueError('No runtime calls to '+str(sorted(required-reached)))

def harvest(root,work,run):
    # Cargo does not fingerprint RUSTC_WRAPPER or its source redirection.
    # Discard only this package's test products in the scratch target.
    run('cargo','clean','--offline','--locked','--profile','test','-p','exact-static-web',cwd=root)
    work=work/'original'
    work.mkdir(exist_ok=True)
    shadow(root,work)
    folder=work/'tree/web/src'
    shutil.copyfile(root/'web/src/sources_pages.rs',folder/'sources_pages.rs')
    (folder/'sources.rs').write_text((root/'web/src/sources.rs').read_text()+
        '\n#[cfg(test)] mod source_oracle {\n'+Path('oracle/fixtures.rs').read_text()+
        Path('oracle/adapter/input.rs').read_text()+'\n}\n'+Path('oracle/limits.rs').read_text())
    target=work/'vectors.jsonl'
    target.unlink(missing_ok=True)
    cfg=dict(os.environ,WEB_SOURCES_BUILD=str(work),WEB_SOURCES_VECTORS=str(target),
             RUSTC_WRAPPER=str(Path('oracle/adapter/wrapper.py').resolve()))
    out=run('cargo','test','--offline','--locked','--config',
        'profile.test.package.exact-static-web.codegen-units=30','-p','exact-static-web',
        '--lib','capture_source_',cwd=root,env=cfg)
    assert 'capture_source_limits ... ok' in out and 'capture_source_vectors ... ok' in out,out
    assert target.stat().st_size>0
    return target.read_text()
