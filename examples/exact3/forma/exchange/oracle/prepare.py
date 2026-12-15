from pathlib import Path
local=Path('exchange/oracle')

def css_stress(c,stock):
    src=(stock/'forma/src/import/mod.rs').read_text()
    css=(stock/'forma/src/css.rs').read_text()
    original=src[src.index('/// One block'):src.index("/// The design's own role")]
    limit=css[css.index('pub(crate) fn over_limit('):].split('\n}',1)[0]+'\n}'
    limit+='\n'+css[css.index('fn depth_words('):].split('\n}',1)[0]+'\n}'
    import re
    constants='\n'.join(re.findall(r'(?m)^.*const MAX_VALUE_(?:DEPTH|BYTES):.*',css))
    program='#![allow(dead_code)]\nmod k;\nmod css {\n'+constants+'\n'+limit+'\n}\nmod import {\n'+original+'\n}\n'
    wire=(local/'wire.rs').read_text()
    program+=wire[wire.index('fn u('):wire.index('fn row(')]
    program+=(local/'reader.rs').read_text()+'\n'+(local/'stress_css.rs').read_text()
    d=c.work/'css-stress'
    c.write(d/'main.rs',program)
    c.write(d/'k.rs',(c.abi/'forma.rs').read_text())
    c.run('rustc','--edition=2021','-O','main.rs','-Lnative='+str(c.abi),'-lstatic=forma','-o','compare',cwd=d)
    count=int(c.run(d/'compare').strip())
    assert count>=1_000_000
    c.stage['css_reader']={'seed':9143,'inputs':count}

def json_stress(c,stock):
    wire=(local/'wire.rs').read_text()
    program='#![allow(dead_code)]\nmod k;\n'+wire[wire.index('fn u('):wire.index('fn row(')]
    program+=(local/'json.rs').read_text()+'\n'+(local/'stress_json.rs').read_text()
    d=stock/'forma/examples/import_json'
    c.write(d/'main.rs',program)
    c.write(d/'k.rs',(c.abi/'forma.rs').read_text())
    c.cargo(stock,'rustc','-p','exact-forma','--example','import_json','--','-Lnative='+str(c.abi),'-lstatic=forma')
    count=int(c.run(c.target_dir/'release/examples/import_json').strip())
    assert count>=1_000_000
    c.stage['json_reader']={'seed':7241,'inputs':count}

def stress(c,stock):
    import runpy
    runpy.run_path(str(local/"cases.py"))["compare"](c,stock)
    css_stress(c,stock)
    json_stress(c,stock)
    runpy.run_path(str(local/"guards.py"))["compare"](c,stock)

def prepare(c,stock):
    pass

def packet():
    src=Path('check/oracle/design.rs').read_text()
    return src.replace("Tape(vec![0;48])","Tape(vec![0;96])")+(local/'packet.rs').read_text()

def instrument(c,dst,example):
    c.write(dst/'xwire.rs',packet())
    h=Path('transactions/oracle/history.rs').read_text()
    op=h[h.index("fn opt("):h.index("fn edit_row(")]+h[h.index("fn frame("):h.index("pub(crate) fn edits(")]
    example=example.replace('mod samples {','mod xwire;mod samples {\n'+op)
    f=dst/'import/mod.rs'
    s=f.read_text().replace('if unfolded(&v).is_none()', 'if crate::samples::ask_literal(&v).is_none()').replace('unfolded(&zeroed).is_none()', 'crate::samples::ask_literal(&zeroed).is_none()')
    s=s.replace('mod engine;', 'pub(crate) mod engine;').replace('mod kinds;','pub(crate) mod kinds;')
    s=s.replace('mod reach;', 'pub(crate) mod reach;').replace('pub(super) fn ','pub(crate) fn ')
    s=s.replace('mod landing;', 'pub(crate) mod landing;')
    landing=dst/'import/landing.rs'
    l=landing.read_text().replace('pub(super) fn ','pub(crate) fn ')
    for stage,prefix in enumerate(('probe.clone()', 'design.clone()', 'laid(')):
        l=l.replace('crate::check_design('+prefix,'crate::samples::observe('+str(stage)+','+prefix)
    c.write(landing,l)
    reach=dst/'import/reach.rs'
    c.write(reach,reach.read_text().replace('pub(super) fn ','pub(crate) fn '))
    c.write(f,s)
    kinds=dst/'import/kinds.rs'
    c.write(kinds,kinds.read_text().replace('crate::check(&text, vocab)','crate::samples::joint(&text, vocab)').replace('pub(super) fn ','pub(crate) fn '))
    return example

def bypass(c,src,group):
    folder=src/'import'
    a=group/'oracle/adapter'
    f=folder/'mod.rs'
    s=f.read_text().replace('mod engine;','pub(crate) mod engine;')
    code=s[:s.index("/// A source name's segments")]+s[s.index("/// Each token's source"):s.index("/// The operations that bring")]
    code+=s[s.index("/// One block"):s.index("/// A stylesheet's custom")]
    code+=s[s.index("/// A rule whose body"):s.index("/// [`css_blocks`]")]
    code+=(a/'roles.rs').read_text()
    c.write(folder/'reach.rs',(a/'reach.rs').read_text())
    code+=(a/'reader.rs').read_text()+(a/'json.rs').read_text()
    c.write(src/'xwire.rs',packet())
    lib=src/'lib.rs'
    c.write(lib,lib.read_text()+'\nmod xwire;\n')
    history=Path("transactions/oracle/adapter/history.rs").read_text()
    code+=history[history.index("fn optional("):history.index("fn record(")]
    code+=history[history.index("fn operation("):history.index("/// Read a change")]
    code+=(a/'reconcile.rs').read_text()
    c.write(f,code)
    f=folder/'engine.rs'
    s=f.read_text()
    code=s[:s.index('/// Name every variable')]+(a/'selectors.rs').read_text()+(a/'engine.rs').read_text()+s[s.index('#[cfg(test)]'):]
    c.write(f,code)
    f=folder/'kinds.rs'
    s=f.read_text()
    code=(a/'kinds.rs').read_text()+s[s.index("/// Why a value of"):s.index("/// `value` on one line")]+s[s.index("#[cfg(test)]"):]
    c.write(f,code)
    f=folder/'landing.rs'
    s=f.read_text()
    c.write(f,(a/'landing.rs').read_text()+s[s.index('#[cfg(test)]'):])
    budget=src/'budget.rs'
    c.write(budget,budget.read_text()+'\npub(crate) fn import_loan<T>(f:impl FnOnce(&mut [u64;4])->T)->T{STORAGE.with_borrow_mut(f)}\n')
    return ['import/landing.rs','import/mod.rs','import/kinds.rs','import/engine.rs','import/reach.rs']
