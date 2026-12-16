use contract_syntax::{Attr,Expr,PreviewDecl,Span};
#[path="abi/previews.rs"] mod kpreview;
include!("options.in");
mod adapted {
    use super::{PreviewDecl,PreviewOptions,Expr,preview_diag,kpreview};
    include!("preview_options.rs");
    pub fn options(p:&PreviewDecl)->(PreviewOptions,Vec<serde_json::Value>) {
        parse_preview_options(p)
    }
}

fn state(o:&PreviewOptions)->[u64;6] {
    [o.width.to_bits() as u64,o.height.to_bits() as u64,(o.scheme=="dark") as u64,
     o.text_scale.to_bits(),o.reduced_motion as u64,o.now.to_bits()]
}

fn compare(p:&PreviewDecl) {
    let (opts,diags)=parse_preview_options(p);
    let (got,issues)=adapted::options(p);
    assert_eq!(state(&opts),state(&got));
    assert_eq!(diags,issues);
    let mut inputs=vec![];
    for a in &p.options {
        let (kind,bits,text)=match &a.value {
            Expr::Number(n,_) => (0,n.to_bits(),""),
            Expr::Str(s,_) => (1,0,s.as_str()),
            Expr::Bool(b,_) => (2,*b as u64,""),
            _ => (3,0,""),
        };
        let mut one=p.clone();
        one.options=vec![a.clone()];
        let (_,d)=parse_preview_options(&one);
        let message=d.first().map_or("",|v|v["message"].as_str().unwrap());
        inputs.push(serde_json::json!([a.name,kind,bits,text,message]));
    }
    println!("{}\t{:?}",serde_json::Value::Array(inputs),state(&opts));
}

include!("measurement.in");
fn main() {
    if std::env::args().nth(1).as_deref()==Some("bench"){
        let file=contract_syntax::parse(include_str!("preview.contract")).unwrap();
        let p=&file.previews()[0];
        return measure("preview options",5000,
            &||{let (o,d)=parse_preview_options(p);(state(&o),d)},
            &||{let (o,d)=adapted::options(p);(state(&o),d)});
    }
    let src=include_str!("preview.contract");
    let file=contract_syntax::parse(src).unwrap();
    for p in file.previews(){compare(p);}
    let span=Span::default();
    let mut p=file.previews()[0].clone();
    p.options.clear();
    compare(&p);
    for key in ["width","height","scheme","text-scale","reduced-motion","now","other",""] {
        for expr in [Expr::Number(-1.0,span),Expr::Number(0.0,span),Expr::Number(f64::NAN,span),
                     Expr::Number(f64::INFINITY,span),Expr::Number(f64::NEG_INFINITY,span),
                     Expr::Number(f64::MAX,span),Expr::Number(f64::MIN_POSITIVE,span),
                     Expr::Number(-0.0,span),Expr::Bool(true,span),Expr::Bool(false,span),
                     Expr::Str("light".into(),span),Expr::Str("dark".into(),span),
                     Expr::Ident("dark".into(),span)] {
            p.options=vec![Attr{name:key.into(),value:expr,span,written:true}];
            compare(&p);
        }
    }
    p.options=vec![Attr{name:"width".into(),value:Expr::Number(100.0,span),span,written:true},
                   Attr{name:"width".into(),value:Expr::Number(-1.0,span),span,written:true}];
    compare(&p);
    for name in ["Banner · Dark Scaled","Bad · Invalid Scheme",""] {
        for filter in ["","Dark Scaled","·","bad","Banner · Dark Scaled"] {
            assert_eq!(kpreview::cli_preview_match(name.as_bytes(),filter.as_bytes()).unwrap(),name.contains(filter));
            println!("F\t{name}\t{filter}\t{}",name.contains(filter));
        }
    }
}
