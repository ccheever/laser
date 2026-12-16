"""Use the syntax owner's codec on the scratch crate to retain private span IDs."""
from pathlib import Path
import runpy, sys

def install_document(syntax):
    module=syntax/'attribute_document.rs'
    if module.exists(): return
    codec=Path(__file__).resolve().parents[4]/'syntax/normalize/oracle/adapter'
    before=sys.path[:]
    try:
        source=runpy.run_path(str(codec/'marshal_ast.py'))['generate'](True)
    finally:
        sys.path[:]=before
    # Keep a pointer only for the duration of this immutable file borrow.
    # Span equality cannot distinguish two equal expressions in different rows.
    start=source.index('match self{',source.index('impl Wire for Expr{'))
    end=source.index('}\nfn read',start)
    source=source[:start]+'let row='+source[start:end]+""";
        if std::ptr::eq(w.cond,self) {w.id=Some(row);}
        row
    """+source[end:]
    source=source.replace('struct Input {','struct Input { cond:*const Expr, id:Option<u64>,')
    start=source.index('struct Output {')
    end=source.index('}',start)
    source=source[:start]+'pub '+source[start:end].replace('    ','    pub ')+source[end:]
    source+='\nimpl Input {\n    fn document'+(codec/'wire_io.rs').read_text().split('    fn document',1)[1]
    source+="""
// Only write is used. No Rust syntax reconstruction on the return path.
fn static_id(_: &str)->&'static str {unreachable!()}
pub fn borrow(file:&File, cond:&Expr)->(Output,Vec<u8>,u32) {
    let mut input=Input {cond,..Default::default()};
    file.write(&mut input);
    assert!(input.nr<u32::MAX && input.np<u32::MAX);
    let kinds=input.ops.chunks_exact(3).filter(|op|op[0]<2).map(|op|op[0] as u8).collect();
    (input.document(),kinds,input.id.expect("condition outside authored file").try_into().unwrap())
}
"""
    module.write_text('#![allow(dead_code,unused_imports,unused_variables)]\n'+source)
    with (syntax/'lib.rs').open('a') as f:
        f.write('\n#[allow(missing_docs)]\npub mod attribute_document;\n')
