mod ceiling {
    include!("../tests/plan_bytes.rs");
    pub fn harvest(){
        let ledger:BTreeMap<String,Ledger>=toml::from_str(include_str!("../../ledger.toml")).unwrap();
        let src=fs::read_to_string(root().join("apps/notes/app.contract")).unwrap();
        let seeded=src.replacen("text \"Save","text \"Save!",1);
        let old=plan_bytes("notes",None).unwrap();
        for (i,(app,limit,input)) in [
            ("hello",ledger["hello"][PLAN_RESOURCE],None),
            ("notes",ledger["notes"][PLAN_RESOURCE],None),
            ("notes",old+1,None),("notes",old,Some(&seeded[..])),("notes",old,None)
        ].into_iter().enumerate(){
            let path=root().join(format!("apps/{app}/app.contract"));
            let (plan,_)=match input {
                Some(text)=>contract::compile_path_source_mapped(&path,text),
                None=>contract::compile_path_mapped(&path),
            }.unwrap();
            let bytes=plan.encode();
            let answer=check_plan(app,limit,input);
            let error=answer.err().unwrap_or_default();
            println!("pub fn test_device_{i}() -> bool:\n\treturn at_ordering_ceiling(app: b\"{app}\", limit: {limit}, plan: {}, error: {})",super::lit(&bytes),super::lit(error.as_bytes()));
        }
    }
}
fn lit(data:&[u8])->String{
    format!("b\"{}\"",data.iter().map(|b|format!("\\x{b:02x}")).collect::<String>())
}
fn main(){
    ceiling::harvest();
    let css=exact_schema::text::FontVariations::from_axes(&[(u32::from_be_bytes(*b"wght"),650.0)]).css();
    let features=exact_schema::text::FontFeatures::default().css();
    println!("pub fn test_schema_styles() -> bool:\n\treturn at_ordering_styles(css: {}, features: {})",lit(css.as_bytes()),lit(features.as_bytes()));
}
