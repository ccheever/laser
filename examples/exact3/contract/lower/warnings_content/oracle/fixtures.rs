use super::*;
use contract_syntax::{Span,Node,Expr,Attr};
fn span(i:u32)->Span {Span::at(i,1,3,2)}
fn attr(i:u32,key:&str,value:&str)->Attr {
    let e=match value {
        "#" => Expr::Ident("bound".into(),span(i)),
        "!" => Expr::Bool(false,span(i)),
        _=>Expr::Str(value.into(),span(i))
    };
    Attr{name:key.into(),value:e,span:span(i),written:true}
}
fn el(i:u32,tag:&str,attrs:Vec<Attr>,children:Vec<Node>)->Node {
    Node::Element{tag:tag.into(),attrs,children,span:span(i),positional:vec![],instance:0}
}
fn when(n:Node)->Node {
    Node::When{tag:0,cond:Expr::Bool(true,span(0)),then:vec![n],otherwise:vec![],span:span(1)}
}
#[test]
fn content_cases(){
    let mut out=vec![];
    for tag in ["link","text","button","box"] {
        for read in ["href","disabled","checked","aria-checked","aria-pressed","aria-selected","press",""] {
            let a=vec![attr(1,":disabled row",""),attr(2,":checked ",""),attr(3,":active cursor",""),
                       attr(4,":active color",""),attr(5,read,"#"),attr(6,"href","")];
            states::dead(&[el(7,tag,a,vec![])],&mut out);
        }
    }
    let dead=|i|el(i,"text",vec![attr(i,":active cursor",""),attr(i,":disabled x","")],vec![]);
    states::dead(&[dead(0),el(2,"row",vec![attr(6,":checked x","")],vec![dead(3),when(dead(4))]),dead(5)],&mut out);
    let target=|i|el(i,"g",vec![attr(8,"id","x")],vec![el(9,"foreignObject",vec![],vec![])]);
    let use_x=|i|el(i,"use",vec![attr(10,"href","#x")],vec![]);
    for extra in [target(1),target(2),when(target(1)),el(3,"g",vec![attr(4,"id","#")],vec![]),
                  el(1,"g",vec![attr(4,"id","x")],vec![]),el(2,"g",vec![],vec![])] {
        svg::use_foreign_object(&[el(0,"svg",vec![],vec![use_x(5),target(1),extra,use_x(5),when(use_x(7))])],&mut out);
    }
}
#[test]
fn part_cases(){
    let source="component App:\n  view:\n    text \"x\"\n";
    let base=contract_syntax::parse(source).unwrap();
    let mut checked=contract_types::check(&base,crate::tags::style).unwrap();
    let mut file=base.clone();
    let call=|name:&str,label:&str| Node::Use{name:name.into(),args:vec![attr(1,"label",label)],children:vec![],span:span(3)};
    for (name,props) in [
        ("RoundButton","label tint press disabled testId"),
        ("EmptyState","symbol title message"),
        ("SummaryCard","label value detail progress symbol"),
    ] {
        let mut part=file.components[0].clone();
        part.name=name.into();
        part.props=props.split(' ').map(|s|contract_syntax::Param{name:s.into(),ty:None,span:span(4)}).collect();
        file.components.push(part);
    }
    file.components[0].view=vec![
        call("RoundButton","1234567"),call("RoundButton","\u{2003}1234567é\n"),
        call("RoundButton","#"),call("EmptyState",""),call("SummaryCard",""),
    ];
    for style in ["none","inset-grouped","grouped","plain","other"] {
        for bg in ["transparent","white"] {
            file.components[0].view.push(el(4,"list",vec![attr(5,"listStyle",style)],
                vec![when(el(6,"section",vec![attr(7,"background-color",bg)],
                vec![call("SummaryCard",""),call("EmptyState","")]))]));
        }
    }
    checked.file=&file;
    parts::round_button_label(&checked);
    parts::empty_state_in_list(&checked);
    parts::summary_card_in_list(&checked);
}
#[test]
fn role_cases(){
    let source="component App:\n  view:\n    text \"x\"\n";
    let base=contract_syntax::parse(source).unwrap();
    let mut checked=contract_types::check(&base,crate::tags::style).unwrap();
    assert_eq!(wc::ARIA,exact_kernel_style::ARIA_ROLES.join(" "));
    for role in ["menu","MenU","unknown\tTABLIST","unknown\u{b}tablist","tree","toolbar","grid","listbox","radiogroup","dialog","alertdialog","#","unknown","link","textbox",""] {
        let attrs=[attr(8,"role",role),attr(9,"aria-level","2")];
        let child=el(2,"button",vec![],vec![]);
        roles::dialog_role("view",&attrs,span(1));
        roles::level_without_heading("row",&attrs);
        roles::button("button",&[when(child)]);
        roles::keys(&attrs,&[],span(1),&roles::controlled(&checked));
        names::refusals(&[el(1,"column",attrs.to_vec(),vec![])]);
    }
    roles::level_without_heading("text",&[attr(3,"aria-level","1"),attr(4,"aria-level","2")]);
    for id in ["#","a","b","c"] {
        for owner in [1,2] {
            for controls in ["#","a b","c"] {
                checked.expanded.root.view=vec![el(owner,"view",vec![attr(5,"aria-controls",controls)],vec![])];
                roles::keys(&[attr(3,"role","tree"),attr(4,"id",id)],&[],span(1),&roles::controlled(&checked));
            }
        }
    }
    for key in ["keycapture","keydown","other"] {
        roles::keys(&[attr(2,"role","grid")],&[when(el(3,"box",vec![attr(4,key,"")],vec![]))],span(1),&roles::controlled(&checked));
    }
    for typ in ["hidden","text","CHECKBOX","radio","file","range","date","time","datetime-local",""] {
        names::refusals(&[el(1,"input",vec![attr(3,"type",typ),attr(4,"placeholder","here")],vec![])]);
    }
    for tag in ["button","link","option","textarea","select","column"]{
        for key in ["aria-label","aria-labelledby","aria-hidden","press"] {
            names::refusals(&[el(1,tag,vec![attr(2,key,"x")],vec![]),el(1,tag,vec![],vec![])]);
        }
    }
    for tag in ["image","text","svg","view","ul","odd"] {
        for v in ["","x"] {
            names::refusals(&[el(1,"button",vec![],vec![when(el(2,tag,vec![attr(3,"alt",v)],vec![]))])]);
        }
    }
}
#[test]
fn sound_cases() {
    use contract_syntax::{BinOp,TemplatePart::{Expr as Hole,Text}};
    let base=contract_syntax::parse("component App:\n  state clip = \"assets/a.wav\"\n  view:\n    text clip\n").unwrap();
    let mut checked=contract_types::check(&base,crate::tags::style).unwrap();
    let mut file=base.clone();
    file.sounds.push(contract_syntax::SoundDecl{source:"assets/b.wav".into(),span:span(5)});
    let lit=|i,s:&str|Expr::Str(s.into(),span(i));
    let path=|i,s:&str|Expr::Template(vec![Text("assets/".into()),Hole(Expr::Ident("v".into(),span(i))),Text(s.into())],span(i));
    let mut out=vec![];
    for src in ["clip","other"] {
        let mut a=attr(1,"src","");
        a.value=Expr::Ident(src.into(),span(9));
        let mut expressions=vec![lit(3,"assets/a.wav"),lit(4,"assets/b.wav"),lit(5,"assets/a.wav2"),
            path(7,".wav"),path(8,".WAV"),lit(9,"x.wav"),lit(3,"assets/a.wav")];
        expressions.push(Expr::Binary(BinOp::Add,Box::new(lit(6,"assets/a.wav")),Box::new(lit(9,".bak")),span(20)));
        expressions.push(Expr::Binary(BinOp::Add,Box::new(lit(6,"asse")),Box::new(lit(9,"ts/a.wav")),span(21)));
        let mut node=el(3,"text",vec![],vec![]);
        if let Node::Element{positional,..}=&mut node{*positional=expressions;}
        checked.expanded.root.view=vec![node,el(4,"audio",vec![a],vec![])];
        for f in [&base,&file] {
            checked.file=f;
            sounds::undeclared(&checked,&mut out);
        }
    }
}
#[test]
fn contrast_cases(){
    for s in ["","light-dark()","light-dark(,)","LIGHT-DARK( white , #fff )",
        "light-dark(white,white,white)","light-dark(transparent,transparent)",
        "light-dark(#fff,#fffffe)", "light-dark(#000,#0008)", "light-dark(bad,bad)",
        "light-dark(,blue)", "light-dark(red,)","light-dark(red,green",
        "light-dark(black,red)", "light-dark(#aaa,#aaa)","light-dark(#949494,#949494)",
        "light-dark(#959595,#959595)", "light-dark(rgb(1,2,3), #010203)",
        "light-dark( rgba(1,2,3,.9999),black)","light-dark(#000,#fff)",
        "\u{3000}light-dark( a),b )\t","AccentColor","accentcolor"] {
        contrast::same_light_dark(s);
        let x=Expr::Str(s.into(),span(1));
        let y=Expr::Str("AccentColor".into(),span(2));
        contrast::dark_accent_fill(&Expr::Ternary(Box::new(Expr::Bool(true,span(3))),Box::new(y),Box::new(x),span(4)));
    }
    contrast::dark_accent_fill(&Expr::Number(42.,span(3)));
    for name in ["AccentColor","light-dark(black,black)"]{
        contrast::dark_accent_fill(&Expr::Ident(name.into(),span(4)));
        for body in [Expr::Ident(name.into(),span(4)),Expr::Str(name.into(),span(4))]{
            contrast::dark_accent_fill(&Expr::Let{name:"x".into(),value:Box::new(Expr::Number(1.,span(2))),
                body:Box::new(body),span:span(5)});
        }
    }
}
#[test]
fn wire_cases(){
    use contract_syntax::TemplatePart as Part;
    let mut out=vec![];
    let member=|base|Expr::Member(Box::new(base),"id".into(),span(9));
    let entry=member(Expr::Ident("e#123".into(),span(3)));
    let top=member(Expr::Call("top".into(),vec![],span(8)));
    let literal=|s:&str|Expr::Str(s.into(),span(9));
    let mask=|s:&str,x:Expr,tail:&str|Expr::Template(vec![Part::Text(s.into()),Part::Expr(x),Part::Text(tail.into())],span(6));
    let prop=|i,key:&str,x:Expr|Attr{value:x,..attr(i,key,"")};
    for fresh in [false,true] {
        for s in ["star","trash","a-b","add_1","foo","a","a-","a_","a.b","_","X","0","a!","","façade"]{
            miswiring::image_source(Some(&literal(s)),fresh,&mut out);
        }
        for keyed in [false,true]{
            for root in [false,true]{
                for s in ["placeholder","none","#"]{
                    miswiring::navigation_split("main",&[attr(1,"navigationSplit",s)],keyed,root,fresh,&mut out);
                }
            }
        }
        let make=|i,x|el(i,"box",vec![prop(i,"navigationKey",x)],vec![]);
        let routes=[when(make(1,entry.clone())),make(2,literal("1")),make(3,literal("x")),make(4,literal(""))];
        for x in [literal("fixed"),literal(""),top.clone(),Expr::Template(vec![Part::Expr(top.clone())],span(2))]{
            for d in [None,Some(span(1)),Some(span(3))]{
                miswiring::navigation_keys(&[prop(2,"navigationKey",x.clone())],&routes,d,fresh,&mut out);
            }
        }
    }
    let args=Expr::Call("f".into(),vec![literal("x\n"),Expr::Number(2.5,span(7)),entry.clone()],span(3));
    let names=[literal(""),literal("a"),literal("a x\u{2003}b"),mask("a",entry.clone(),"b"),
        mask("b",top,""),mask("a",args,"c"),mask("",Expr::Bool(true,span(1)),""),
        Expr::Ternary(Box::new(literal("c")),Box::new(literal("x")),Box::new(literal("y")),span(7))];
    let row=el(2,"box",vec![attr(2,"id","a")],vec![el(3,"button",vec![attr(3,"id","b")],vec![])]);
    let outside=el(7,"button",vec![attr(4,"id","x")],vec![]);
    for a in &names{
        for b in &names{miswiring::names_may_match(a,b);}
        for key in ["swipeLeading","swipeTrailing"]{
            miswiring::swipe(&[prop(4,key,a.clone())],&[],true,&mut out);
            for c in ["a","other"] {
                miswiring::swipe(&[attr(1,"swipeContent",c),prop(4,key,a.clone())],&[row.clone(),outside.clone()],true,&mut out);
            }
        }
    }
}
#[test]
fn count_cases(){
    use contract_syntax::{TemplatePart as Part,BinOp};
    let base=contract_syntax::parse("component App:\n  view:\n    text \"x\"\n").unwrap();
    let mut checked=contract_types::check(&base,crate::tags::style).unwrap();
    let make=|i,word:&str,x:Expr|Expr::Template(vec![Part::Expr(x),Part::Text(word.into())],span(i));
    let num=|i|Expr::Number(1.,span(i));
    for word in [" cats"," aS"," ss"," its"," boss"," us"," ibis"," bees!"," XES"," Was"," berries"," CITIES"," guys"," cases"," kilos"," people"," children"," men"," women"," feet"," teeth"," mice"," geese"," dishes"," watches"," kisses"," boxes"," quizzes"," kgs","  things","\tthings","news"," Xs",""]{
        let mut node=el(1,"text",vec![],vec![]);
        if let Node::Element{positional,..}=&mut node{
            positional.push(make(2,word,num(8)));
            positional.push(make(2," apples",num(7)));
            positional.push(make(3," cars",num(5)));
            positional.push(make(6,word,Expr::Str("n".into(),span(1))));
        }
        checked.expanded.root.view=vec![node];
        counts::count_plural(&checked);
    }
    for op in [BinOp::Eq,BinOp::Ne,BinOp::Lt,BinOp::Le,BinOp::Gt,BinOp::Ge,BinOp::Add]{
        for (a,b) in [(1.,3.),(2.,3.), (3.,2.),(3.,1.),(3.,3.)]{
            let cond=Expr::Binary(op,Box::new(Expr::Number(a,span(8))),Box::new(Expr::Number(b,span(9))),span(7));
            checked.expanded.root.view=vec![Node::When{tag:0,cond,then:vec![Node::Element{tag:"text".into(),positional:vec![make(10," cats",num(11))],attrs:vec![],children:vec![],span:span(12),instance:0}],otherwise:vec![],span:span(6)}];
            counts::count_plural(&checked);
        }
    }
}

#[test]
fn style_cases(){
    let mut map=TextStyles::new();
    let mut keys=vec![];
    let mut data=vec![];
    let mut result=vec![];
    for (line,col,end,src,i,tag) in [(3,1,2,0,0,"button"),(1,1,3,2,1,""),(3,1,2,0,0,"button"),
        (3,1,2,0,0,"title"),(3,1,2,0,0,"box"),(3,1,2,0,1,"box"),(3,1,2,2,1,"box"),
        (3,1,3,2,1,"box"),(3,1,3,2,1,"box"),(3,2,3,2,0,"é"),(0,u32::MAX,2,2,1,"é")]{
        let key=(Span::at(line,col,end,src),i,tag.to_string());
        for n in [line,col,end,src,i,u32::try_from(tag.len()).unwrap()]{data.extend(n.to_le_bytes());}
        data.extend(tag.as_bytes());
        result.extend(u32::try_from(map.range(..key.clone()).count()).unwrap().to_le_bytes());
        let id=keys.iter().position(|k|k==&key);
        result.extend(id.map_or(u32::MAX,|n|u32::try_from(n).unwrap()).to_le_bytes());
        if map.insert(key.clone(),None).is_none(){keys.push(key);}
    }
    wc::save(22,&data,&result);
}

#[test]
fn dialog_and_branch_edges(){
    use contract_syntax::TemplatePart;
    let mut out=vec![];
    for tag in ["dialog","box"]{
        for key in ["navigationPresentation","popover","role","irrelevant"]{
            roles::dialog_role(tag,&[attr(1,"role","dialog"),attr(2,key,"#")],span(3));
        }
    }
    let mut control=el(1,"button",vec![],vec![]);
    for blank in [""," \t","\u{a0}","x"]{
        if let Node::Element{positional,..}=&mut control{
            *positional=vec![Expr::Template(vec![TemplatePart::Expr(Expr::Str(blank.into(),span(2)))],span(3))];
        }
        names::refusals(&[control.clone()]);
    }
    let missing=el(1,"box",vec![attr(7,"id","x")],vec![]);
    let use_x=el(2,"use",vec![attr(3,"href","#x")],vec![]);
    let svg=el(4,"svg",vec![],vec![use_x.clone(),el(1,"g",vec![attr(5,"id","x")],vec![el(6,"foreignObject",vec![],vec![])])]);
    svg::use_foreign_object(&[missing,svg.clone()],&mut out);
    svg::use_foreign_object(&[use_x,svg],&mut out);
    let src="component App:\n  view:\n    text \"x\"\n";
    let base=contract_syntax::parse(src).unwrap();
    let mut checked=contract_types::check(&base,crate::tags::style).unwrap();
    for (op,role) in [("toolbarPlacement","toolbar"),("keycapture","grid"),("keydown","listbox")]{
        roles::keys(&[attr(1,"role",role),attr(2,op,"#")],&[],span(1),&roles::controlled(&checked));
    }
    let mut a=attr(4,"aria-controls","");
    a.value=Expr::Ternary(Box::new(Expr::Bool(true,span(3))),Box::new(Expr::Str("a b".into(),span(3))),Box::new(Expr::Str("c".into(),span(4))),span(5));
    checked.expanded.root.view=vec![el(3,"input",vec![a],vec![])];
    for id in ["a","b","c","d"]{
        roles::keys(&[attr(1,"role","tree"),attr(2,"id",id)],&[],span(1),&roles::controlled(&checked));
    }
    for state in [":hover row",":disabled",":active cursor",":active cursor ",":checked data",":checked",":checked ",":disabled a",":disabledx x","::active x"]{
        states::dead(&[el(1,"box",vec![attr(1,state,"#")],vec![])],&mut out);
    }
}

#[test]
fn svg_names(){
    let path=el(4,"path",vec![],vec![]);
    let svg=el(2,"svg",vec![],vec![path.clone()]);
    for children in [
        vec![svg.clone()],vec![svg.clone(),path.clone()],
        vec![el(3,"svg",vec![],vec![svg.clone(),path.clone()])],
        vec![when(svg.clone())],
    ]{
        names::refusals(&[el(1,"button",vec![],children)]);
    }
}

#[test]
fn expression_identity(){
    use contract_syntax::{OutcomeSubject,TypeExpr,TemplatePart};
    let base=contract_syntax::parse("component App:\n  view:\n    text \"x\"\n").unwrap();
    let mut checked=contract_types::check(&base,crate::tags::style).unwrap();
    let typed=|i,n:&str|Expr::Typed(Box::new(Expr::None(span(i))),TypeExpr::Option(Box::new(TypeExpr::Named(n.into(),span(i))),span(i)),span(i));
    let subject=|i,n:&str|Expr::EnumMatch{
        subject:Box::new(Expr::Ident("x".into(),span(i))),arms:vec![],
        outcome:Some(Box::new(OutcomeSubject{name:n.into(),is_mutation:false,gate:None})),span:span(i)
    };
    for (a,b) in [(typed(4,"u"),typed(7,"u")),(typed(4,"v"),typed(7,"u")),
        (subject(4,"u"),subject(7,"u")),(subject(4,"v"),subject(7,"u")),
        (Expr::Number(-0.,span(4)),Expr::Number(0.,span(7))),
        (Expr::Number(f64::NAN,span(4)),Expr::Number(f64::NAN,span(7)))]{
        let wrap=|e,key|Attr{value:Expr::Template(vec![TemplatePart::Expr(e)],span(5)),..attr(2,key,"")};
        checked.expanded.root.view=vec![el(3,"input",vec![wrap(a,"aria-controls")],vec![])];
        roles::keys(&[attr(1,"role","tree"),wrap(b,"id")],&[],span(1),&roles::controlled(&checked));
    }
    let mask=|end:&str|Expr::Template(vec![TemplatePart::Text("a".into()),
        TemplatePart::Expr(Expr::Ident("v".into(),span(7))),TemplatePart::Text(end.into())],span(3));
    for x in ["","b","ab","bb"]{
        for y in ["","b","ab","bb"]{miswiring::names_may_match(&mask(x),&mask(y));}
    }
}

#[test]
fn scoped_counts(){
    use contract_syntax::{Expr as E,TemplatePart as P,TypeExpr,Param,FnDecl};
    let base=contract_syntax::parse("component App:\n  view:\n    text \"x\"\n").unwrap();
    let mut c=contract_types::check(&base,crate::tags::style).unwrap();
    for seed in 0..128{
        count_sample(&mut c,seed);
        counts::count_plural(&c);
    }
    let mut file=base.clone();
    file.fns.push(FnDecl{name:"title".into(),params:vec![Param{name:"n".into(),ty:None,span:span(1)}],
        ret:TypeExpr::Named("string".into(),span(1)),
        body:E::Template(vec![P::Expr(E::Ident("n".into(),span(7))),P::Text(" cards".into())],span(1)),span:span(1)});
    c.file=&file;
    c.types.shapes.fns.insert("title".into(),(vec![contract_types::Ty::Number],contract_types::Ty::String));
    count_sample(&mut c,6);
    counts::count_plural(&c);
    c.types.components.clear();
    counts::count_plural(&c);
}
