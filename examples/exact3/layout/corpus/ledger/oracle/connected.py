"""Link the producers available to the ledger without changing their files."""
import hashlib
from pathlib import Path
import runpy
from check import OUT, SRC, integrated_code, native, wasm
from workspace import put

def build():
    groups=['styles','generator','engine','captures','ledger']
    path=OUT/'connected.lsrk'
    from inputs import shared
    from check import SOURCES, join
    # The captures transfer path imports lc_message_box. Keep this
    # arena-taking operation internal to the portable translation unit.
    needed=[*shared, Path('shared/messages.lsrk')]
    remaining=[p for p in needed if str(p) not in SOURCES]
    path.write_text(integrated_code(groups)+"\n"+join(remaining))
    return dict(groups=groups,sha256=hashlib.sha256(path.read_bytes()).hexdigest(),
                native=native(path),wasm32=wasm(path))

def producers(src):
    original=(SRC/'generate.rs').read_text()
    i=original.index('{',original.index('pub fn generate('))
    put(src/'generate.rs',(original[:i+1]+'\n    crate::lc_generator::generate(seed)'+original[original.index('\n}',i):]).encode())
    put(src/'lc_generator.rs',Path('generator/oracle/adapter.rs').read_bytes())
    original=(SRC/'document.rs').read_text()
    i=original.index('    pub fn html(')
    put(src/'document.rs',(original[:i]+"""    pub fn html(&self)->String {crate::lc_styles::render(self,false,false)}
    pub fn browser_html(&self)->String {self.browser_html_as(false)}
    pub fn browser_html_as(&self,calc:bool)->String {crate::lc_styles::render(self,true,calc)}"""+original[original.index('\n}',i):]).encode())
    put(src/'lc_styles.rs',Path('styles/oracle/adapter.rs').read_bytes()+b'\n'+Path('styles/oracle/pack.rs').read_bytes())
    main=src/'main.rs'
    put(main,main.read_bytes()+b'\nmod lc_generator; use lc as lc_gen; mod lc_styles;\n')
    for group in ('engine','captures'):
        runpy.run_path(group+'/oracle/overlay.py')['install'](src,SRC)

if __name__=='__main__': print(build())

def trace():
    import re
    # Observe entry at the generated ABI boundary, once per symbol per test
    # executable. Rust assertions and all call arguments stay unchanged.
    def mark(match):
        name=match[1]
        return match[0]+'\n    static ONCE: std::sync::Once=std::sync::Once::new(); ONCE.call_once(||eprintln!("ledger-gate '+name+'"));'
    source=(OUT/'connected.rs').read_text()
    changed=re.sub(r'^pub fn (lc_\w+)\(.*\{$',mark,source,flags=re.M)
    assert changed!=source
    # Test replacement of the actual process and cluster-key answers after
    # the K call, preserving the trace even when a caller drops an answer.
    for symbol,change in {
        'lc_main_run':"dst[0]=b'!';",
        'lc_run':'state[3]=10;',
        'lc_main_status':'out_ret=77;',
        'lc_shape_key':'out_ret=0;',
    }.items():
        i=changed.index('pub fn '+symbol+'(')
        j=changed.index('    Ok(out_ret)',i)
        assert j<changed.index('\n}',i)
        changed=changed[:j]+f'    if std::env::var("LC_LEDGER_REPLACE").as_deref()==Ok("{symbol}") {{ {change} }}\n'+changed[j:]
    put(OUT/'observed.rs',changed.encode())
