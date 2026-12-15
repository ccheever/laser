use std::io::Write;
use super::{*,projection::*};
fn hex(s:&[u8])->String { s.iter().map(|b|format!("{b:02x}")).collect() }
fn save(op:u32,t:Tree,out:&[LowerError]) {
    let mut bytes=Vec::new();
    for e in out {
        let i=IDS.iter().position(|v|*v==e.id).unwrap();
        let s=e.span;
        bytes.extend([24+e.message.len() as u32,i as u32,s.line,s.col,s.end_col,s.source_id].into_iter().flat_map(u32::to_le_bytes));
        bytes.extend(e.message.as_bytes());
    }
    record(op,t,&bytes);
}
fn record(op:u32,t:Tree,bytes:&[u8]){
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

pub(super) fn visit(op:u32,view:&[Node],styles:&[StyleDecl],out:&mut Vec<LowerError>){
    let before=out.len();
    match op {
        2=>width::width_padding(view,styles,out),
        3=>container::flex_on_block(view,styles,out),
        4=>scroll_bound::scroll_grows(view,styles,out),
        12=>transform_drag::check(view,styles,out),
        _=>unreachable!()
    }
    let mut t=Tree::new();
    t.styles(styles);
    t.view(view);
    save(op,t,&out[before..]);
}
pub(super) fn text(view:&[Node],styles:&[StyleDecl],lowered:&TextStyles,out:&mut Vec<LowerError>){
    let before=out.len();
    width::text_px_width(view,styles,lowered,out);
    let mut t=Tree::new();
    t.styles(styles);
    t.nodes(view,Some(lowered));
    save(7,t,&out[before..]);
}
pub(super) fn fixed(route:(&str,&[Attr]),children:&[Node],out:&mut Vec<LowerError>){
    let mut t=Tree::new();
    t.route(route,children,out);
    let before=out.len();
    fixed_beside::fixed_beside(route,children,out);
    save(5,t,&out[before..]);
}
pub(crate) fn axis(defaults:&[(StyleId,&str)],rows:&[Attr])->Option<bool>{
    let value=width::horizontal_flex(defaults,rows);
    record(13,Tree::axis(defaults,rows),&[match value {None=>0,Some(false)=>1,Some(true)=>2}]);
    value
}
fn element(tag:&str,attrs:Vec<Attr>,children:Vec<Node>,line:u32)->Node{
    Node::Element{tag:tag.into(),attrs,children,positional:vec![],span:Span::at(line,2,6,3),instance:0}
}
fn attr(key:&str,text:&str)->Attr{
    let span=Span::point(14,11);
    let value=match text.as_bytes().first(){
        Some(b'@')=>Expr::Ident(text[1..].into(),span),
        Some(b'#')=>Expr::Number(text[1..].parse().unwrap(),span),
        Some(b'!')=>Expr::Bool(text=="!true",span),
        _=>Expr::Str(text.into(),span)
    };
    Attr{name:key.into(),value,span,written:true}
}
fn node(tag:&str,args:&[(&str,&str)],children:Vec<Node>,line:u32)->Node {
    element(tag,args.iter().map(|(k,v)|attr(k,v)).collect(),children,line)
}
#[test]
fn view_cases(){
    for display in ["","flex"," FLEX ","block","unset","initial","grid","inline-flex","@dynamic"]{
        for dir in ["","row","row-reverse","column","column-reverse","initial","unset","other","@d"] {
            let mut rows=vec![];
            if !display.is_empty(){rows.push(attr("display",display))}
            if !dir.is_empty(){rows.push(attr("flex-direction",dir))}
            axis(&[(StyleId::Display,"flex"),(StyleId::FlexDirection,"column")],&rows);
        }
    }
    let style=StyleDecl{name:"Card".into(),base:None,params:vec![],reduced_motion:vec![],attrs:vec![attr("width","100%"),attr("gap","#7"),attr("padding","2px")],span:Span::default()};
    let run=|op,view:&[Node]|visit(op,view,std::slice::from_ref(&style),&mut vec![]);
    for tag in ["box","view","header","button","link","column","form","scroll","row","text"] {
        for args in [vec![("class","@Card")],vec![("class","@Other")],vec![("class","Card")],vec![("gap","#1"),("gap","#2"),("align-items","start"),("flex-wrap","wrap")],vec![("grid-auto-flow","row")],vec![("appearance","none"),("justify-content","start")],vec![("background","red"),("gap","#2")],vec![("appearance","auto"),("background","red"),("gap","#2")]] {
            let n=node(tag,&args,vec![],3);
            run(3,&[n.clone(),n]);
        }
    }
    for value in ["auto"," AUTO ","initial","2","20px","auto auto","2 40px","@x","unset","bad"]{
        for name in ["columns","column-count","column-width","display"]{
            run(3,&[node("view",&[(name,value),("gap","#1"),("row-gap","#3"),("column-gap","#4"),("justify-content","end")],vec![],2)]);
        }
    }
    for (name,values) in [
        ("width",vec!["100%"," 100 %","100.00%","99.999%","#100","@n","100px"]),
        ("position",vec!["static","absolute","fixed","relative","sticky","@x"]),
        ("box-sizing",vec!["content-box","border-box"]),
        ("display",vec!["none","@x","block"]),
        ("padding",vec!["#0","#1","0px 0 0 3%","0 1rem 2px","0 0 1","1em","@x","0 0 0 0 2"]),
        ("padding-inline",vec!["0","1 0","0 1","0 0 0","@x"]),
        ("border",vec!["1px solid red","solid","2px dashed hidden","0.1% double","1px ridge","0 solid","none","2px"]),
    ]{
        for v in values {
            let mut args=vec![("width","100%")];
            if name!="border" {args.push(("padding","#2"))}
            args.push((name,v));
            let n=node("box",&args,vec![],13);
            run(2,&[n.clone(),n]);
        }
    }
    for tag in ["view","row","column","section","form","scroll","header","button"]{
        for (k,v) in [("display","flex"),("display","@x"),("display","block"),("flex-direction","column-reverse"),("flex-direction","row"),("flex-direction","@x"),("display","grid")]{
            run(2,&[node(tag,&[(k,v)],vec![node("view",&[("class","@Card")],vec![],4)],3)]);
        }
    }
    for (k,v) in [("flex","auto"),("flex","#1"),("flex","1 0 auto"),("flex","0 0 0%"),("flex","@f"),("flex-grow","#2"),("flex-basis","auto"),("overflow-y","hidden"),("overflow","hidden scroll"),("height","1px")]{
        for (wk,wv) in [("min-height","auto"),("min-height","#0"),("min-height","@x"),("height","auto"),("max-height","none"),("position","sticky"),("flex-shrink","#0"),("overflow","visible"),("flex","@x")]{
            let scroll=node("scroll",&[("flex","#1"),(k,v)],vec![],7);
            let wrap=node("column",&[(wk,wv)],vec![scroll],5);
            run(4,&[node("column",&[("height","100%")],vec![wrap],2)]);
        }
    }
    for (k,v) in [("height","33vh"),("height","calc(2px)"),("height","50%"),("max-height","10 rem"),("position","fixed"),("navigationKey","a")]{
        let scroll=node("view",&[("overflow-y","scroll"),("flex-grow","#2")],vec![],9);
        let a=node("column",&[],vec![scroll.clone(),scroll],8);
        let b=node("column",&[],vec![a],7);
        run(4,&[node("column",&[(k,v),("inset","0 10% 0 3px")],vec![b],1)]);
    }
    for tag in ["view","button","text","input","textarea","svg","foreignObject","dialog"]{
        for (k,v) in [("font-size","1rem"),("font","12px Arial"),("font-size","12px"),("font-size","1em"),("position","fixed"),("position","absolute"),("display","none"),("width","2em"),("width","#0"),("width","50%"),("min-width","#60"),("max-width","12px"),("flex","#1")]{
            let child=node("text",&[("text","hi"),("width","20px")],vec![],12);
            let n=node(tag,&[("width","#40"),(k,v)],vec![child],7);
            text(&[n],&[],&TextStyles::new(),&mut vec![]);
        }
    }
    for v in ["#48","#49","48px","48pxpx","@x"]{
        for tag in ["row","column","view","header"]{
            let list=node("list",&[("flex","#1")],vec![],4);
            let side=node("text",&[("width",v)],vec![],3);
            let when=Node::When{tag:7,cond:Expr::Bool(true,Span::default()),then:vec![side.clone()],otherwise:vec![],span:Span::default()};
            for other in [side,when,node("button",&[],vec![],5),node("view",&[("background","red")],vec![],6)]{
                let body=node(tag,&[],vec![other.clone(),list.clone(),other],9);
                fixed(("view",&[]),&[node("header",&[],vec![],1),body],&mut vec![]);
            }
        }
    }
}
