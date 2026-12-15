from pathlib import Path

def prepare(c,stock):
    pass

def instrument(c,dst,example):
    c.write(dst/'check_wire.rs',Path('check/oracle/design.rs').read_text())
    f=dst/'check.rs'
    body=f.read_text()
    init=body[body.index("    // A base name the design"):body.index("    let tuples = c.axes();")]
    probe='pub(crate) fn axis_probe(design:&Design,vocab:&Vocab)->(Vec<u8>,Vec<Diagnostic>){\n'+init+Path('check/oracle/axisprobe.rs').read_text()
    c.write(f,body+'\n'+probe)
    return example.replace('mod samples {','mod check_wire;\nmod samples {')

def bypass(c,src,group):
    local=group/'oracle'
    adapter=local/'adapter'
    lib=src/'lib.rs'
    c.write(lib,lib.read_text().replace('mod bound;', 'mod check_wire;\nmod bound;'))
    c.write(src/'check_wire.rs',(local/'design.rs').read_text()+(adapter/'view.rs').read_text())
    f=src/'trace.rs'
    code=f.read_text()
    c.write(f,(adapter/'trace.rs').read_text()+'\n'+code[code.index("/// What a token"):])
    c.write(src/'checked.rs',(adapter/'cache.rs').read_text())
    f=src/'bound.rs'
    code=f.read_text()
    text=code[:code.index('impl Walk {')]+code[code.index('/// The deepest a chain'):code.index('/// Every value, name')]
    import re
    for key in ('AXES','WHENS','REFERENCE_DEPTH'):
        n=re.search(r'const FORMA_'+key+r': u32=(\d+)',(group/'bounds.lsrk').read_text())[1]
        assert 'pub const MAX_'+key+': usize = '+n+';' in text
    c.write(f,text+(adapter/'bounds.rs').read_text())
    return ['bound.rs','checked.rs','trace.rs']
