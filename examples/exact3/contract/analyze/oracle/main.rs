#[cfg(ca_bench)] mod bench;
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
    #[cfg(ca_bench)] if std::env::args().len()>1 {return bench::bench()}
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
    let dir=std::path::PathBuf::from(std::env::var("LANE_ROOT").unwrap()).join("rust/contract/cli/tests/fixtures/read-after-write");
    let mut paths:Vec<_>=dir.read_dir().unwrap().map(|x|x.unwrap().path()).collect();
    paths.sort();
    for path in paths{
        let s=std::fs::read_to_string(&path).unwrap();
        let f=contract_syntax::parse(&s).unwrap();
        let checked=contract_types::check(&f, |_|false).unwrap();
        let d=Doc::expanded(&f,&checked.expanded);
        emit(3,&d,ca::read_after_assign(&checked))
    }
    for body in [
        "send saved = keep(count)\n    send saved = keep(count)",
        "send saved = keep(count)\n    saved = none",
        "saved = none\n    send saved = keep(count)",
        "send saved = keep(count)\n    clear()",
        "if count == 1:\n      send saved = keep(count)\n    if count == 2:\n      send saved = keep(count)",
        "if count == 1:\n      send saved = keep(count)\n    send saved = keep(count)",
        "if count == 1:\n      send saved = keep(count)\n    else:\n      saved = none",
        "send saved = keep(count)\n    submit()",
    ]{
        let src=format!("component App:
  mutation saved as shape string
  state count = 0
  action clear:
    saved = none
  action submit:
    send saved = keep(count)
  action go:
    {body}
  view:
    button \"go\" press=go
");
        let f=contract_syntax::parse(&src).unwrap();
        let checked=contract_types::check(&f, |_|false).unwrap();
        let d=Doc::expanded(&f,&checked.expanded);
        emit(4,&d,ca::check_all(&checked).err().unwrap_or_default());
        emit(5,&d,ca::send_assigned(&checked))
    }
    for s in feeds(){
        let f=contract_syntax::parse(&s).unwrap();
        let checked=contract_types::check(&f, |_|false).unwrap();
        let d=Doc::expanded(&f,&checked.expanded);
        emit(2,&d,ca::check_all(&checked).err().unwrap_or_default())
    }
}
fn feeds()->Vec<String>{
    let capture="some(page + step)";
    let action="action advance\n    more feed";
    [(capture,action),("some(feed.length)",action),
        ("some(size)","derive size = feed.length"),
        ("some(tick)","derive tick = performanceNow()"),
        (capture,"task load key=hasMore(feed):\n    change(increase)\n  action increase\n    step = step + 1"),
        (capture,"task tick when performanceNow() > 1:\n    every(100, advance)\n  action advance\n    more feed")
    ].map(|(next,extra)|format!("component App:
  state step = 1
  resource feed = fetch(cursor)
    pages cursor: number
    next (page, prev) => {next}
    limit 4
    as shape number
  {extra}
  view:
    text \"ok\"
")).into()
}
