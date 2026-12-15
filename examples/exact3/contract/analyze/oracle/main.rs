#[path="adapter/wire.rs"] mod wire;
use wire::Doc;
use contract_analyze as ca;
use std::fmt::Write;
fn hex(bytes:&[u8])->String {
    let mut s=String::new();
    for b in bytes {write!(s,"{b:02x}").unwrap()}
    s
}
fn emit(op:u32,d:&Doc,errors:Vec<ca::AnalyzeError>) {
    let mut out=Vec::new();
    for e in errors {
        for (id,span,msg) in std::iter::once((e.id,e.span,e.message))
            .chain(e.related.into_iter().map(|r|("",r.span,r.note))) {
            out.extend(id.as_bytes());
            out.push(0);
            let index=d.spans.iter().position(|&s|s==span).expect("missing span");
            out.extend((index as u32).to_le_bytes());
            out.extend(msg.as_bytes());
            out.push(0);
        }
    }
    println!("{op}:{}:{}",hex(&d.data),hex(&out));
}
fn main(){
    let app="component App:\n  view:\n    text \"ok\"\n";
    let mut state=7103u32;
    for flags in (0..16).chain((0..8).map(|_|{state=state.wrapping_mul(1664525).wrapping_add(1013904223);state>>28})){
        let src=format!("{}{}{}",if flags&1!=0 {"app App uses [routes]\n"}else{""},
            if flags&2!=0 {"routes nav\n  home \"/\"\n"}else{""},app);
        let mut f=contract_syntax::parse(&src).unwrap();
        if flags&4!=0 {f.components.clear()}
        if flags&8!=0 {f.theme=Some(contract_syntax::ThemeDecl{entries:vec![],span:contract_syntax::Span::point(20,1)})}
        let d=Doc::file(&f);
        for root in [false,true] {emit(root as u32,&d,ca::check_routes_root(&f,root).err().into_iter().collect())}
    }
}
