use crate::css::Item;
type Request=(u32,String,u32,Vec<u8>);
thread_local!{static CLOG:std::cell::RefCell<Vec<Request>>=const{std::cell::RefCell::new(vec![])};}
pub(super) fn depth_trace(tag:usize,n:u32){
    CLOG.with_borrow_mut(|v|v.push((tag as u32,String::new(),n,vec![])));
}
struct Palette;
impl fold::Names for Palette{
    fn named(&mut self,s:&str)->Result<fold::Named,FoldError>{
        use fold::{Named as N,Half,Folded as F};
        let pix=|r,g,b|Half::legacy(exact_color::Rgba8{r,g,b,a:1.});
        let v=match s{
            "n"=>N::Number(3.),"zero"=>N::Number(0.),
            "caption"=>N::Length(measure::Length::Px(5.)),"dur"=>N::Duration(0.3),"ease"=>N::Easing("ease".into()),
            "font"=>N::Type(typeface::Type{style:None,weight:None,size:measure::Length::Px(12.),leading:None,family:None}),
            "stack"=>N::Family("Inter".into()),"shade"=>N::Shadow(shadow::Shadows{text:false,list:vec![]}),
            "accent"=>N::Color(F::One(pix(23,61,105))),"pair"=>N::Color(F::Pair(pix(255,0,0),pix(0,34,150))),
            "Canvas"|"LinkText"|"-exact-secondary-label"=>N::Role(s.to_owned()),
            "role"=>N::Color(F::Host(fold::Host::Role("Canvas".into()))),_=>N::Unknown
        };
        let (tag,bytes)=cname(&v);
        CLOG.with_borrow_mut(|list|list.push((10,s.to_owned(),tag,bytes)));
        Ok(v)
    }
}
fn fold_case(text:&str){
    let Ok(items)=css::parse(text) else{return};
    let mut s=vec![];qitems(&mut s,&items);CLOG.take();
    let mut answer=vec![];
    match fold::color(&items,&mut Palette){
        Ok(c)=>{u(&mut answer,0);answer.extend(cfold(&c))}
        Err(e)=>{
            u(&mut answer,match e.id{"forma-kind"=>1,"forma-syntax"=>2,"forma-unknown-token"=>3,
                "forma-var"=>4,"forma-residual"=>5,"forma-reference-depth"=>6,id=>panic!("{id}")});
            answer.extend(e.message.as_bytes())
        }
    }
    let mut x=vec![];
    for (op,key,tag,data) in CLOG.take(){
        let mut want=op.to_le_bytes().to_vec();want.extend(key.as_bytes());
        row(17,&s,&x,&want);
        u(&mut x,tag);u(&mut x,data.len() as u32);x.extend(data)
    }
    row(17,&s,&x,&answer)
}
fn folds(){
    let mut all=include!("../inputs/color_literals.rs");
    all.extend(include_str!("../inputs/folds.txt").lines().map(str::to_string));
    for entry in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"),"/tests/corpus")).unwrap(){
        let p=entry.unwrap().path();
        if p.extension().is_some_and(|x|x=="forma"){
            for line in std::fs::read_to_string(p).unwrap().lines(){
                if let Some((_,v))=lex::split_comment(line).0.split_once('='){
                    let s=v.trim();
                    if s.starts_with('#')||s.contains("color")||s.contains("rgb")||s.contains("light-dark")||s.contains("okl")||s.contains("hsl"){all.insert(s.to_owned());}
                }
            }
        }
    }
    for text in all {fold_case(&text)}
    for depth in [511,512]{
        let _levels:Vec<_>=(0..depth).map(|_|crate::real_bound::deeper().unwrap()).collect();
        fold_case("contrast-color(#fff)");
    }
}
