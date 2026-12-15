use super::{*,projection::*};
fn hex(s:&[u8])->String { s.iter().map(|b|format!("{b:02x}")).collect() }
fn save(op:u32,t:Tree,out:&[LowerError]) {
    use std::io::Write;
    let mut bytes=Vec::new();
    for e in out {
        let i=IDS.iter().position(|v|*v==e.id).unwrap();
        let s=e.span;
        bytes.extend([24+e.message.len() as u32,i as u32,s.line,s.col,s.end_col,s.source_id].into_iter().flat_map(u32::to_le_bytes));
        bytes.extend(e.message.as_bytes());
    }
    let line=format!("{op}\t{}\t{}\n",hex(&t.finish()),hex(&bytes));
    std::fs::OpenOptions::new().create(true).append(true).open(std::env::var("WL_CAPTURE").unwrap()).unwrap().write_all(line.as_bytes()).unwrap();
}
pub(super) fn line(attrs:&[Attr],out:&mut Vec<LowerError>){
    let before=out.len();
    line_height::multiplier(attrs,out);
    let mut t=Tree::new();
    t.attrs(attrs);
    save(1,t,&out[before..]);
}
#[test]
fn layout_cases(){
    let at=Span::at(5,2,9,17);
    let mut inputs=vec![f64::NEG_INFINITY, -1., 0., 4.0_f64.next_down(),4.,4.0_f64.next_up(),4.25,f64::MAX,f64::INFINITY,f64::NAN];
    let mut seed=71u32;
    for _ in 0..10 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        inputs.push((seed%900) as f64/100.);
    }
    for text in include!("edits_cases.rs"){
        inputs.push(text.parse().unwrap());
        line(&[Attr{name:"line-height".into(),value:Expr::Str(text.into(),at),span:at,written:true}],&mut vec![]);
    }
    for n in inputs {
        line(&[Attr{name:"line-height".into(),value:Expr::Number(n,at),span:at,written:true}],&mut vec![]);
    }
    let num=|n|Box::new(Expr::Number(n,Span::point(n as u32,3)));
    let choice=Expr::Match{var:"b".into(),subject:num(7.),some:num(6.),none:num(5.),span:at};
    let expr=Expr::Ternary(num(8.),Box::new(choice),num(4.),at);
    let mut attrs=vec![];
    for name in ["line-height","line-heights","line-height"] {
        attrs.push(Attr{name:name.into(),value:expr.clone(),span:at,written:false});
    }
    line(&attrs,&mut vec![]);
}
