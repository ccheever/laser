"""Run the original locked workspace with only local recording or forwarding modules."""
from pathlib import Path
import os
import re
import sys

OUT = Path(os.environ['TMPDIR'])
RUST = Path(os.environ['RUST_TREE']).resolve()
ARGS = ['cargo','test','--offline','--locked','--release','--no-fail-fast']


def put(path, data):
    if not path.is_file() or path.read_bytes()!=data:
        path.write_bytes(data)


def tree(name):
    # Copy only the two packages being overlaid. Preserve the relative
    # paths to parity tests and to data included from elsewhere in Exact3.
    root=OUT/name
    root.mkdir(exist_ok=True)
    for folder in ('', 'layout'):
        (root/folder).mkdir(exist_ok=True)
        for item in (RUST/folder).iterdir():
            if item.name in {'.git','target','layout','corpus','parity'}: continue
            target=root/folder/item.name
            if item.is_dir():
                if not target.is_symlink(): target.symlink_to(item, target_is_directory=True)
            else:
                put(target,item.read_bytes())
    for package in ('layout/corpus','layout/parity'):
        for item in (RUST/package).rglob('*'):
            dest=root/item.relative_to(RUST)
            if item.is_dir():
                dest.mkdir(parents=True,exist_ok=True)
            elif item.is_file():
                dest.parent.mkdir(parents=True,exist_ok=True)
                if item.suffix=='.rs' and dest.exists() and item.name in {
                        'main.rs','parity.rs','grid_fractions.rs','geometry.rs','box_page.rs','scroll_hosts.rs','ranges.rs'}: continue
                put(dest,item.read_bytes())
    return root


def cases(run):
    root=tree('recording')
    src=root/'layout/corpus/src'
    for name in ('cases','rounds','policies'): (OUT/(name+'.jsonl')).unlink(missing_ok=True)
    put(src/'scroll_tap.rs',Path('oracle/scroll_tap.rs').read_bytes())
    original=RUST/'layout/corpus/src'
    put(src/'main.rs',(original/'main.rs').read_bytes().replace(b'mod scroll_hosts;',b'#[path="scroll_tap.rs"] mod scroll_hosts;'))
    f='controls/grid_fractions.rs'
    put(src/f,(original/f).read_bytes()+b'\n'+Path('oracle/corpus.rs').read_bytes())
    log=run(*ARGS,'-p','exact-layout-corpus','--bin','exact-layout-corpus','lc_oracle','--','--test-threads=1',
            cwd=root,env={'LC_RECORD':str(OUT)})
    assert b'2 passed; 0 failed' in log
    return {n:(OUT/(n+'.jsonl')).read_bytes() for n in ['cases','rounds','policies']}


def adapter():
    root=tree('integrated')
    src=root/'layout/corpus/src'
    (root/'layout/corpus/tests/lc_process.rs').unlink(missing_ok=True)
    (src/'lc_original.rs').unlink(missing_ok=True)
    for file in Path('oracle/adapter').glob('*.rs'):
        if file.name not in {'ranges.rs','geometry.rs','box_page.rs','scroll_hosts.rs'}: continue
        data=file.read_bytes()
        if file.name=='geometry.rs':
            original=(RUST/'layout/corpus/src/geometry.rs').read_bytes()
            tests=original[original.index(b'#[cfg(test)]\nmod tests'): ]
            data+=b'\n'+tests
        put(src/file.name,data)
    document=(RUST/'layout/corpus/src/document.rs').read_text()
    start=document.index('    pub fn html(')
    end=document.index('\n}',start)
    document=document[:start]+"""    pub fn html(&self)->String {crate::lc_styles::render(self,false,false)}
    pub fn browser_html(&self)->String {self.browser_html_as(false)}
    pub fn browser_html_as(&self,calc:bool)->String {crate::lc_styles::render(self,true,calc)}"""+document[end:]
    put(src/'document.rs',document.encode())
    put(src/'lc_styles.rs',Path('styles/oracle/adapter.rs').read_bytes()+b'\n'+Path('styles/oracle/pack.rs').read_bytes())
    for name in ('layout/corpus/src/main.rs' ,'layout/parity/tests/parity.rs'):
        raw=(RUST/name).read_bytes()
        if 'corpus' in name: raw+=b'\nmod lc_styles;\n'
        for lib,module in [('corpus','lc'),('measurements','lc_store')]:
            if 'parity' in name and lib=='measurements': continue
            raw+=f'\n#[link(name="{lib}",kind="static")] extern "C" {{}}\n'.encode()
            raw+=f'#[allow(dead_code,unused_imports)] mod {module} {{ include!(concat!(env!("LC_LIB"),"/{lib}.rs")); }}\n'.encode()
        put(root/name,raw)
    original=(RUST/'layout/corpus/src/generate.rs').read_text()
    for signature, body in [
        ('pub fn generate(', 'crate::lc_generator::generate(seed)'),
        ('pub fn minimum_admitted(', 'crate::lc::lc_generate_minimum(self as u32).unwrap() as usize'),
        ('pub fn refusal(', 'crate::lc_generator::refusal(self)'),
        ('pub fn for_seed(', 'crate::lc_generator::family(seed)'),
        ('fn fmt(', 'output.write_str(&crate::lc_generator::family_text(*self))'),
        ('pub fn strata(', 'crate::lc_generator::strata(self)'),
        ('pub fn stratum(', 'crate::lc_generator::stratum(seed)'),
        ('pub fn variety(', 'crate::lc_generator::variety(corpus,set)'),
    ]:
        i=original.index(signature)
        indent=original[original.rfind('\n',0,i)+1:i]
        assert not indent.strip() and original.count(signature)==1,signature
        start=original.index('{',i)
        end=original.index('\n'+indent+'}',start)
        original=original[:start+1]+'\n'+indent+'    '+body+original[end:]
    put(src/'generate.rs',original.encode())
    put(src/'lc_generator.rs',Path('generator/oracle/adapter.rs').read_bytes())
    put(src/'main.rs',(src/'main.rs').read_bytes()+b'\nmod lc_generator;\nuse lc as lc_gen;\n')
    import runpy
    from check import INTEGRATED_GROUPS
    for name in INTEGRATED_GROUPS:
        if name in ('styles','generator'): continue  # installed above
        directory=Path(name,'oracle').resolve()
        sys.path.insert(0,str(directory))
        try:
            runpy.run_path(str(directory/'overlay.py'))['install'](src,RUST/'layout/corpus/src')
        finally:
            sys.path.pop(0)
    # The standalone computed probe attaches a session to the Rust browser.
    # The combined adapter already has the captures group's K transport.
    main=src/'main.rs'
    source=main.read_text()
    provider='#[cfg_attr(test, path="observed_browser.rs")] mod browser;'
    if provider in source:
        assert source.count(provider)==1 and 'lc_browser_start_for' in (src/'browser.rs').read_text()
        put(main,source.replace(provider,'mod browser;').encode())
    return root


def suite(run, package, root, env=None):
    # The three roots have identical relative manifest paths. Cargo can
    # reuse the instrumented test binary for pristine sources with older
    # mtimes. Separate stock artifacts. The overlay already has its own
    # fingerprint via RUSTFLAGS and the static library path.
    target=['--target-dir',OUT/'stock-target'] if env is None else []
    command=[*ARGS,*target,'-p','exact-layout-'+package,'--','--nocapture','--test-threads=2']
    code,log=run(*command,cwd=root,env=env,failure=None)
    label=('adapter-' if env else 'stock-')+package
    (OUT/(label+'.log')).write_bytes(log)
    assert b'::lc_oracle' not in log and b'scroll_tap.rs' not in log, label
    counts=re.findall(rb'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;',log)
    if len(counts)!={'parity':2,'corpus':3}[package]:
        raise RuntimeError(log.decode(errors='replace')[-3000:])
    totals={k:sum(map(int,col)) for k,col in zip(['passed','failed','ignored'],zip(*counts))}
    rows=re.search(rb'controls-paragraph-line-edges-differing.tsv is not .*?kept and gone: \d+ rows',log,re.S)
    diagnostic=rows.group().decode().splitlines() if rows else []
    failures=re.findall(r'^    ([a-z_]+::[a-z0-9_:]+)$',log.decode(errors='replace'),re.M)
    failures.sort()
    assert len(failures)==totals['failed'] and totals['passed']>0,(label,totals,failures)
    assert code==(101 if failures else 0),(label,code,failures)
    pages=log.count(b'lc K page ')
    assert (pages>0)==bool(env), (label,pages)
    print(label,totals,'page calls',pages,flush=True)
    if diagnostic: print('\n'.join(diagnostic),flush=True)
    return dict(**totals,exit=code,failures=failures,diagnostic=diagnostic,pages=pages)


def process_test(run,root,env):
    # Only this extra integration test sees the scripted child. Neither
    # original suite sees a stand-in browser or additional test functions.
    fake=OUT/'process'
    fake.mkdir(exist_ok=True)
    runner=fake/'bun'
    put(runner,(f'#!{sys.executable}\n'+Path('oracle/child.py').read_text()).encode())
    runner.chmod(0o755)
    src=root/'layout/corpus'
    extra=src/'tests/lc_process.rs'
    stock=src/'src/lc_original.rs'
    try:
        put(stock,(RUST/'layout/corpus/src/box_page.rs').read_bytes())
        put(extra,Path('oracle/process.rs').read_bytes())
        log=run(*ARGS,'-p','exact-layout-corpus','--test','lc_process','--','--test-threads=1',
                env={**env,'LC_FAKE':str(fake)},cwd=root)
        assert b'1 passed; 0 failed' in log
    finally:
        extra.unlink(missing_ok=True)
        stock.unlink(missing_ok=True)
    return 6


def integrate(run):
    root=adapter()
    env={'LC_LIB':str(OUT),'RUSTFLAGS':f'-Lnative={OUT}','CARGO_TARGET_DIR':str(OUT/'adapter-target')}
    sys.path.insert(0,str(Path('inline/oracle').resolve()))
    from overlay import attach
    result={'inline':attach(root)}
    for package in ['parity','corpus']:
        result[package]={'stock':suite(run,package,RUST),
                         'adapter':suite(run,package,root,env)}
    result['child_traces']=process_test(run,root,env)
    result['matched']=all(all(r['stock'][k]==r['adapter'][k] for k in r['stock'] if k!='pages')
                          for r in (result['parity'],result['corpus']))
    result['passed']=result['matched'] and all(
        result[p]['adapter']['exit']==0 and result[p]['adapter']['pages']>0
        for p in ['parity','corpus'])
    return result
