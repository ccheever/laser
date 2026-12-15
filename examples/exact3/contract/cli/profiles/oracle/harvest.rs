use contract::{CompileError,Manifest};
use contract_syntax::Span;
mod view;
mod picker;
mod orientationlock;
mod terminal;
mod snapshot {
    use super::*;
    use contract::snapshot::admits;
    include!("refusal.rs");
    pub mod values;
}
use view::View;
fn hex(data:&[u8])->String {
    data.iter().map(|x|format!("{x:02x}")).collect()
}
fn result(v:&View,check:Result<(),Vec<CompileError>>)->Vec<u8>{
    let mut out=vec![];
    for e in check.err().unwrap_or_default(){
        assert!(e.file.is_none() && e.related.is_empty());
        let p=out.len();
        let idx=v.spans.iter().position(|s|*s==e.span).unwrap();
        out.extend([0;4]);
        out.extend(view::size(idx).to_le_bytes());
        out.extend(e.id.as_bytes());
        out.push(0);
        out.extend(e.message.as_bytes());
        let n=view::size(out.len());
        out[p..p+4].copy_from_slice(&n.to_le_bytes());
    }
    out
}
fn check(profile:u8,src:&str,m:Manifest){
    let f=contract_syntax::parse(src).unwrap_or_else(|e|panic!("{e:?} {src}"));
    let v=View::file(&f,profile);
    let (arg,answer)=match profile {
        1=>(m.json["orientation"].as_str().unwrap_or("").as_bytes().to_owned(),orientationlock::check_manifest(&f,&m)),
        2=>(View::manifest(&m),picker::check_manifest(&f,&m)),
        3=>(vec![],terminal::check(&f)),
        4=>(vec![],contract::watch::check(&f)),
        _=>unreachable!()
    };
    println!("{}\t{}\t{}\t{}",profile,hex(&v.data),hex(&arg),hex(&result(&v,answer)));
}
fn orient(src:&str,word:Option<&str>){
    check(1,src,Manifest{json:serde_json::json!({"orientation":word}),..Default::default()});
}
include!("fixtures.rs");
fn main(){
    fixtures();
    for tag in ["canvas","audio","video","iframe","svg","picture","text"] {
        check(3,&format!("component A\n  view\n    {tag} width=1.25 padding=\".5CH 2lh 3px\"\n"),Manifest::default());
    }
    for word in ["", "0", "auto", "100%", "   5e1ch", "1.ch", "space.md", "radius.full", "none", "min-content","fit-content","max-content", "1px", "2lh\u{2003}3px"] {
        check(3,&format!("component A\n  view\n    column width=\"{word}\"\n"),Manifest::default());
    }
    check(3,"component A\n  view\n    column width=(true ? \"1lh\" : 2)\n", Manifest::default());
    let choices=["portrait","landscape","any","natural","portrait-primary","portrait-secondary","landscape-primary","landscape-secondary","current","none","invalid"];
    let mut seed=0x1069u32;
    for allowed in choices {
        for lock in choices {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let tag=["column","dialog","column popover=\"auto\""][(seed%3)as usize];
            orient(&format!("component A\n  view\n    {tag}\n      text \"x\" orientationlock=\"{lock}\"\n    column orientationlock=\"{lock}\"\n"),Some(allowed));
        }
    }
}
