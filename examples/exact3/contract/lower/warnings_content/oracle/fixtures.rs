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
