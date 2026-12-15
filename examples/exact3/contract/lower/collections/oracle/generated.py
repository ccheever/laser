"""Reuse the actual private predicate with its syntax types and error IDs."""
def reference(manifest,work):
    src=(manifest/'src/collection.rs').read_text()
    css=(manifest/'src/intersect.rs').read_text()
    (work/'reach.rs').write_text('''
mod intersect {
''' + css[css.index('pub(crate) fn css_number'):css.index('pub(crate) fn margin')] + '''
}
mod reference {
    use contract_syntax::{Attr,Expr,Span};
    type LowerError=(&'static str,&'static str);
    fn err(id:&'static str,text:&'static str,_:Span)->Result<(),LowerError>{Err((id,text))}
''' + src[src.index('fn string('):src.index('/// Whether a virtualized list')] +
src[src.index('fn reach_margin('):src.index('impl Lowerer')] + '''
    pub fn refusal(a:&Attr,active:bool)->&'static str {
        reach_margin(a,active).unwrap_err().1
    }
    pub fn check(a:&Attr,active:bool)->u32{
        match reach_margin(a,active) {
            Ok(())=>0, Err(("lower-list-virtualized",_))=>1, Err(("lower-reach-margin",_))=>3,
            other=>panic!("unexpected reach result {other:?}")
        }
    }
}
''')
