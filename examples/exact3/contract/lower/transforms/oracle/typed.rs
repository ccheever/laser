#[path="ty.rs"]
mod wire;

fn typed(v: &mut String) {
    use crate::native_typed::{fits, receives, names_case};
    use contract_types::Ty;
    let mut pair = |decl: &str, ty: &Ty| {
        writeln!(v,"type\t{}\t{}\t{}\t{}", hex(decl.as_bytes()), hex(&wire::ty_bytes(ty)),
                 fits(decl,ty),receives(ty,decl)).unwrap();
    };
    let marker = Ty::Record("MapMarker".into());
    let markers = Ty::List(Box::new(marker.clone()));
    let kinds = "option<enum<plain|buy|order>>";
    for (d,t) in [
        ("option<MapMarker[]>",&markers), ("MapMarker[]",&markers),
        ("option<number>",&Ty::Option(Box::new(Ty::Number))),
        ("handle<track>",&Ty::String), ("MapMarker[]",&marker),
        ("number",&Ty::String), ("Other[]",&markers), (kinds,&Ty::String),
        (" map ",&Ty::Record("map".into())), ("list< bool >", &Ty::BoundedList(Box::new(Ty::Bool),0)),
        ("bool", &Ty::Bool), ("string", &Ty::String), ("unreadable",&Ty::Unknown),
        ("list<number>",&Ty::Number), ("number",&Ty::Option(Box::new(Ty::Number))),
        ("option<option<string>>",&Ty::String), ("unit",&Ty::Unit),
        ("enum<>",&Ty::Enum(vec![])), ("enum<foo>", &Ty::Enum(vec![" foo".into()])),
        ("enum< a | b >", &Ty::Enum(vec!["b".into(),"a".into()])),
        ("enum<ä|😀>", &Ty::Enum(vec!["😀".into()])),
        ("enum<a|b>", &Ty::Enum(vec!["a|b".into()])),
    ] { pair(d,t); }
    for cs in [&["plain","buy"][..], &["rent"], &["rent","order","late"], &["rent","order"]] {
        let t=Ty::Enum(cs.iter().map(|s|s.to_string()).collect());
        pair("enum<rent|order>",&t);
        pair("option<enum<rent|order>>",&Ty::Option(Box::new(t.clone())));
        pair("enum<rent|order>[]",&Ty::List(Box::new(t.clone())));
        pair("enum<order|rent>",&t);
        pair("string",&t);
    }
    for decl in ["handle","handle<","handle<x"] {
        pair(decl,&Ty::Number);
        pair(decl,&Ty::String);
    }
    for (d,s) in [(kinds,"order"),("enum<plain|buy>","plain"),(kinds,"rent"),("string","order"),
        ("\u{2004}enum< ä | b > ","ä"), ("enum<a|>",""), ("option< enum<a>>","a"),
        ("enum<>",""),("enum",""),("enum<a|b","a"),("option<option<enum<a>>>","a")] {
        writeln!(v,"case\t{}\t{}\t{}",hex(d.as_bytes()),hex(s.as_bytes()),names_case(d,s)).unwrap();
    }
}
