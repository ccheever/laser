use serde_json::json;
use contract_syntax::lex_raw::{scan_raw,RawKind};

use contract_syntax::{File, Attr,Node, Span,SyntaxError};
use std::ops::Range;
include!("remove.rs");
fn main(){
    for name in ["","--","--ink","class","style","@style-list","state --","state --ink",":hover color","--a b","--x --y","color","style color","padding","aria-label","margin-left","background","xx"," x","abc  --y","--z:"]{
        let row=name.split_once(' ').map_or(name,|(_,s)|s);
        let flags=u8::from(name.starts_with("--"))+2*u8::from(!name.starts_with("--")&&row.starts_with("--"))
            +4*u8::from(matches!(name,"class"|"style"|contract_syntax::ast::STYLE_LIST_ATTR))+8*u8::from(contract_lower::tags::style(row));
        println!("{}",json!(["attr",name,flags]));
    }
    for text in ["","--","a","--a","a--b","--a=1","--a == red","// --a=2","\"--a=2\"","`--a=2`","--a\t=4",
        "foo(--a)", "foo(\n--a=\"blue\")","component App:\n  view:\n    column --ink=\"red\"\n","component App:\n  view:\n    text \"é\" color=\"var(--a)\"\n"]{
        let scan=scan_raw(text).iter().any(|t|t.kind==RawKind::Ident && t.text(text).starts_with("--"));
        println!("{}",json!(["scan",text,scan,text.contains('(')]));
    }
    let base="component App:\n  view:\n    column";
    for (lead,trail) in [(" ","\n"),("  ","  \n"),("\n      ","\r\n"),("\n      "," // stay\n"),("\n      ","  \n"),("\n      ","\n"),(" "," // stay\n"),(" ",""),("\n      ","")]{
        for attr in ["--ink=\"red\"","--ink=\"//\""] {
            let source=format!("{base}{lead}{attr}{trail}");
            let after=contract::migrate_source(&source).unwrap();
            let file=contract_syntax::parse_source_partial_raw(&source,0).ok().unwrap();
            let Node::Element{attrs,..}=&file.components[0].view[0] else {panic!()};
            let mut editor=Editor::new(&source,&file);
            editor.remove(attrs.iter().find(|a|a.name=="--ink").unwrap()).unwrap();
            let r=&editor.edits[0].0;
            assert_eq!(format!("{}{}",&source[..r.start],&source[r.end..]),after);
            let a=base.len()+lead.len();
            println!("{}",json!(["remove",source,a,a+attr.len(),after,r.start,r.end]));
        }
    }
}
