"""Run pristine and overlaid suites with independent Cargo fingerprints."""
import os
import re
import runpy
from pathlib import Path
from check import OUT, RUST, SRC, run
from workspace import ARGS, put, tree


def overlay(name='captures-adapter'):
    root=tree(name)
    src=root/'layout/corpus/src'
    link=b'''
#[link(name="captures", kind="static")] extern "C" {}
#[allow(dead_code, unused_imports)]
mod lc { include!(concat!(env!("LC_LIB"),"/captures.rs")); }
'''
    for path in ('layout/corpus/src/main.rs','layout/parity/tests/parity.rs'):
        put(root/path,(RUST/path).read_bytes()+link)
    put(src/'box_page.rs',Path('oracle/adapter/box_page.rs').read_bytes())
    # Use the same HTML and generator entry points as the lead.
    for name in ('styles','generator'):
        data=Path(name+'/oracle/adapter.rs').read_bytes()
        if name=='styles': data+=b'\n'+Path('styles/oracle/pack.rs').read_bytes()
        put(src/('lc_'+name+'.rs'),data)
    put(src/'main.rs',(src/'main.rs').read_bytes()+b'\nmod lc_styles; mod lc_generator; use lc as lc_gen;\n')
    doc=(SRC/'document.rs').read_text()
    a=doc.index('    pub fn html(')
    b=doc.index('\n}',a)
    put(src/'document.rs',(doc[:a]+'''    pub fn html(&self)->String {crate::lc_styles::render(self,false,false)}
    pub fn browser_html(&self)->String {self.browser_html_as(false)}
    pub fn browser_html_as(&self,calc:bool)->String {crate::lc_styles::render(self,true,calc)}'''+doc[b:]).encode())
    gen=(SRC/'generate.rs').read_text()
    a=gen.index('{',gen.index('pub fn generate('))
    put(src/'generate.rs',(gen[:a+1]+'\n    crate::lc_generator::generate(seed)'+gen[gen.index('\n}',a):]).encode())
    runpy.run_path('captures/oracle/overlay.py')['install'](src,SRC)
    assert (src/'captures_tests.rs').read_bytes()==(SRC/'captures_tests.rs').read_bytes()
    return root


def suites(adapt):
    label='adapter' if adapt else 'stock'
    root=overlay() if adapt else RUST
    env={'LC_LIB':str(OUT),'RUSTFLAGS':f'-Lnative={OUT}'} if adapt else {}
    target=OUT/'adapter-target' if adapt else Path(os.environ['CARGO_TARGET_DIR'])/'layout-corpus-oracle'
    code,log=run(*ARGS,'--target-dir',target,'-p','exact-layout-corpus','-p','exact-layout-parity',
        '--','--nocapture','--test-threads=2',env=env,cwd=root,failure=None)
    (OUT/(label+'.log')).write_bytes(log)
    text=log.decode(errors='replace')
    groups=re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;',text)
    if len(groups)!=5:
        print(text[-3000:])
        raise RuntimeError(label+' suite incomplete')
    def total(rows):
        return dict(zip(['passed','failed','ignored'],[sum(map(int,col)) for col in zip(*rows)]))
    rows=re.search(r'controls-paragraph-line-edges-differing.tsv is not .*?kept and gone: \d+ rows',text,re.S)
    failed=re.findall(r'^    ([a-z_]+::[a-z0-9_:]+)$',text,re.M)
    cases=re.findall(r'^test captures::tests::(\w+) \.\.\. (ok|ignored)',text,re.M)
    pages=log.count(b'lc K page ')
    assert (pages>0)==adapt and len(cases)==7
    report=dict(exit=code,corpus=total(groups[:3]),parity=total(groups[3:]),captures=sorted(cases),
        failures=failed,diagnostic=rows.group().splitlines() if rows else [],pages=pages)
    print(label,report,flush=True)
    return report


def integrated(names):
    stock=suites(False)
    adapter=suites(True)
    from forwarding import check
    guards=check(OUT/'captures-adapter/layout/corpus/src',SRC,names)
    assert all(stock[k]==adapter[k] for k in stock if k!='pages')
    assert not stock['failures'] or stock['failures']==['controls::paragraph_edges::paragraph_edges_match_the_browser']
    return dict(stock=stock,adapter=adapter,forwarding=guards,matched=True,passed=stock['exit']==0)
