use element_k::*;
const ABSENT:u32=u32::MAX;
fn word(n:usize)->u32 {n.try_into().expect("syntax index exceeds u32")}
fn opt(b:Option<bool>)->u32 {b.map_or(ABSENT,u32::from)}
fn named(s:Option<&str>)->&[u8]{s.unwrap_or_default().as_bytes()}
fn percent(e:&Expr)->bool {
    let mut rows=Vec::new();
    // Express each string by the result of the same K leaf query. A
    // scalar never straddles the boundary between two borrowed pages.
    let bytes=b"%";
    let mut stack=vec![];
    for e in e.walk().collect::<Vec<_>>().into_iter().rev() {
        let edges:Vec<_>=e.operands().map(|_|stack.pop().unwrap()).collect();
        let data=match e {
            Expr::Str(s,_)=>{
                let mut rest=s.as_str();
                let mut found=0;
                while !rest.is_empty() && found==0 {
                    let end=rest.floor_char_boundary(ABSENT as usize);
                    let (part,next)=rest.split_at(end);
                    found=cl_elements_percent(&[1,0,word(part.len())],part.as_bytes()).unwrap();
                    assert!(found<=1);
                    rest=next;
                }
                [1,0,found]
            }
            Expr::Ternary(..)=>[2,edges[1],edges[2]],
            Expr::Match{..}=>[3,edges[1],edges[2]],
            Expr::Let{..}=>[4,edges[0],edges[1]],
            _=>[0,0,0]
        };
        stack.push(word(rows.len()/3));
        rows.extend(data);
    }
    match cl_elements_percent(&rows,bytes).unwrap(){0=>false,1=>true,_=>panic!("invalid expression")}
}
fn attr_id(a:&Attr)->u32 {
    let (kind,value)=match &a.value {
        Expr::Str(s,_)=>(1,s.as_bytes()),
        Expr::Ident(s,_)=>(2,s.as_bytes()),
        Expr::Bool(true,_)=>(3,&[][..]),
        _=>(0,&[][..])
    };
    cl_elements_attr(a.name.as_bytes(),value,kind).unwrap()
}
fn attr_ids(a:&[Attr])->Vec<u32>{a.iter().map(attr_id).collect()}
fn message(code:u32,tag:&str,name:&str,span:Span)->LowerError{
    let id=match code{
        1=>"lower-attr-value",2|3|8|16=>"lower-attr-tag",
        4=>"lower-keyboardgeometrychange-root",5=>"lower-navigate-root",
        6=>"lower-state-target",7=>"lower-unknown-attr",9..=11=>"lower-positional",
        12=>"lower-appearance",14=>"lower-hit-slop",15|17|18=>"lower-leaf-children",
        20|21=>"lower-transform-drag-handlers",22..=30=>"lower-gesture-handler",
        _=>panic!("invalid element diagnostic {code}")
    };
    let size=512usize.saturating_add(tag.len().saturating_mul(2)).saturating_add(name.len());
    let mut buf=vec![0;size.min(ABSENT as usize)];
    let n=cl_elements_message(code,tag.as_bytes(),name.as_bytes(),&mut buf).unwrap();
    assert_ne!(n,ABSENT);
    buf.truncate(n as usize);
    LowerError{id,message:String::from_utf8(buf).unwrap(),span}
}
fn check(phase:u32,tag:&str,parent:Option<&str>,attrs:&[Attr],kind:NodeType,first:bool,span:Span)->Result<(),LowerError>{
    let mut ids=attr_ids(attrs);
    if phase==0 {
        for (k,a) in ids.iter_mut().zip(attrs) {
            if matches!(*k,4|5) && percent(&a.value){*k|=256;}
        }
    }
    let result=cl_elements_check(phase,tag.as_bytes(),named(parent),&ids,kind as u32,first).unwrap();
    let code=result as u32;
    if code==0{return Ok(())}
    let a=&attrs[(result>>32) as usize];
    Err(message(code,tag,&a.name,if matches!(code,4|5){span}else{a.span}))
}
fn view(list:&[Node])->Vec<u32> {
    enum Item<'n>{List(&'n[Node]),Node(&'n Node)}
    let mut stack=vec![Item::List(list)];
    let mut rows=Vec::new();
    while let Some(item)=stack.pop(){
        match item {
            Item::List(list)=>{
                rows.extend([13,word(list.len()),0]);
                stack.extend(list.iter().rev().map(Item::Node));
            }
            Item::Node(n)=>{
                let (kind,width)=match n {
                    Node::Element{..}=>(0,1),Node::Use{..}=>(1,1),Node::Children{..}=>(2,0),
                    Node::When{..}=>(3,2),Node::Each{..}=>(4,1),Node::Match{..}=>(5,2),
                    Node::MatchArms{arms,..}=>(6,word(arms.len())),Node::Empty(_)=>(7,0),
                    Node::Hole(_)=>(8,0),Node::Let{..}=>(9,1),Node::WithStyle{..}=>(10,1),
                    Node::Section{..}=>(11,1),Node::Slot{..}=>(12,0)
                };
                let tag=match n {
                    Node::Element{tag,..}=>cl_elements_child_tag(tag.as_bytes()).unwrap(),
                    _=>0
                };
                rows.extend([kind,width,tag]);
                let lists=n.child_lists().take(width as usize).collect::<Vec<_>>();
                stack.extend(lists.into_iter().rev().map(Item::List));
            }
        }
    }
    rows
}
fn gesture_row(c:&exact_motion::gesture::GestureClause)->[u32;3]{
    use exact_motion::gesture::{GestureClause,GestureProgram,GestureSpec,ReleaseRule,CommitDirection};
    use exact_motion::Property;
    match c {
        GestureClause::Program(GestureProgram::Single(p))=>{
            let prop=match p.property{Property::Translate=>1,Property::Height=>2,_=>0};
            let rule=match p.release {
                ReleaseRule::CommitThreshold{direction,..}=>match direction {
                    CommitDirection::Positive=>1,CommitDirection::Negative=>2,CommitDirection::Either=>3
                },
                ReleaseRule::SnapDetents{..}=>4,ReleaseRule::ReturnToRest=>5
            };
            [0,prop,rule]
        }
        GestureClause::Program(GestureProgram::TransformPair(_))=>[1,0,0],
        GestureClause::Recognizer{spec,..}=>match spec{
            GestureSpec::Tap{required_taps,..}=>[2,u32::from(*required_taps),0],
            GestureSpec::LongPress{..}=>[3,0,0],
            GestureSpec::Pan{..}=>[4,0,0],
            _=>[5,0,0]
        }
    }
}
