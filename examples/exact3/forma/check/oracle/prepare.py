from pathlib import Path

def prepare(c,stock):
    pass

def instrument(c,dst,example):
    c.write(dst/'check_wire.rs',Path('check/oracle/design.rs').read_text())
    folds=dst/'check/fold_tokens.rs'
    c.write(folds,folds.read_text().replace('    fn note_bases(', '    pub(super) fn note_bases(').replace('    fn alias(', '    pub(super) fn alias('))
    measured=folds.read_text().replace('self.dials.insert(dial.name.value.as_str(), (d, other));',
        'TRIALS.with_borrow_mut(|x|x.push((d,other.clone(),reach.clone()))); self.dials.insert(dial.name.value.as_str(), (d, other));')
    measured=measured.replace('if self.value(i, tuple).is_some_and(|v| Some(v) != base)',
        'let reply=self.value(i,tuple); VISITS.with_borrow_mut(|x|x.push((i,tuple,reply.clone()))); if reply.is_some_and(|v| Some(v) != base)')
    measured=measured.replace('self.at.push(None);','self.at.push(None); HIDDEN.with_borrow_mut(|x|x.push(tuple));')
    c.write(folds,measured)
    f=dst/'check.rs'
    body=f.read_text()
    init=body[body.index("    // A base name the design"):body.index("    let tuples = c.axes();")]
    probe='pub(crate) fn axis_probe(design:&Design,vocab:&Vocab)->(Vec<u8>,Vec<Diagnostic>){\n'+init+Path('check/oracle/axisprobe.rs').read_text()
    body=body.replace('let folded = css::parse(&d.value.value)','CHECK_REQUESTS.with_borrow_mut(|q|q.push(i)); let folded = css::parse(&d.value.value)')
    probe+='\nthread_local!{static CHECK_REQUESTS:std::cell::RefCell<Vec<usize>>=const{std::cell::RefCell::new(vec![])};}\n'
    probe+='pub(crate) fn registry_probe(design:&Design,vocab:&Vocab,keys:&[&str])->(Vec<u8>,Vec<u8>,Vec<Diagnostic>){\n'+init+Path('check/oracle/registryprobe.rs').read_text()
    probe+='\npub(crate) fn kind_probe(design:&Design,vocab:&Vocab)->(Vec<u8>,Vec<Diagnostic>){\n'+init+Path('check/oracle/kindprobe.rs').read_text()
    probe+='\npub(crate) fn pair_probe(design:&Design,vocab:&Vocab,values:&[Vec<Value>])->(Vec<u8>,Vec<Diagnostic>){\n'+init+Path('check/oracle/pairprobe.rs').read_text()
    probe+='\npub(crate) fn scope_probe(design:&Design,vocab:&Vocab,traced:bool,events:&[(u32,u32,&str)])->(Vec<u8>,Vec<u8>){\n'+init+Path('check/oracle/scopeprobe.rs').read_text()
    probe+='\npub(crate) fn walk_probe(design:&Design,vocab:&Vocab,op:u32,traced:bool)->(Vec<u8>,Vec<Diagnostic>){\n'+init+Path('check/oracle/walkprobe.rs').read_text()
    probe+='\npub(crate) fn split_probe(design:&Design,vocab:&Vocab)->(Option<Folded>,Option<Folded>,Option<Folded>,Vec<Diagnostic>,Vec<Diagnostic>){\n'+init+Path('check/oracle/splitprobe.rs').read_text()
    probe+='\npub(crate) fn sweep_probe(design:&Design,vocab:&Vocab)->(Vec<u8>,Vec<u8>,Vec<Diagnostic>){\n'+init+Path('check/oracle/sweepprobe.rs').read_text()
    probe+='\npub(crate) fn stage_probe(design:&Design,vocab:&Vocab,extra:&[Diagnostic])->(Vec<u8>,Vec<Diagnostic>){\n'+init+Path('check/oracle/stageprobe.rs').read_text()
    c.write(f,body+'\n'+probe)
    example=example.replace('mod samples {','mod samples {\n'+Path('color/oracle/colorpack.rs').read_text().replace('fn cfold(', 'pub(crate) fn cfold('))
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
    f=src/'check.rs'
    code=f.read_text()
    types=code[code.index('/// A design'):code.index("struct Checker<'a>")]
    imports=code[code.index('use crate::fold::'):code.index('use exact_color::')]
    head='#[cfg(test)]\nmod influence_tests;\n'+imports+types
    head+=code[code.index("type CheckResult"):code.index("/// Check `design`")]
    c.write(f,head+'\n'.join((adapter/name).read_text() for name in ['check.rs','compare.rs','run.rs']))
    skipped=['check/'+x+'.rs' for x in ('scope','inherit','fold_tokens','pairs')]
    for path in skipped:
        c.write(src/path,'// See the joined K semantic checker.\n')
    fold=src/'fold.rs'
    c.write(fold,fold.read_text()+'\npub(crate) fn pack_check(f:&Folded)->Vec<u8>{cfold(f)}\npub(crate) fn unpack_check(s:&[u8])->Folded{ColorReader(s).folded()}\n')
    return ['bound.rs','checked.rs','trace.rs','check.rs']+skipped
