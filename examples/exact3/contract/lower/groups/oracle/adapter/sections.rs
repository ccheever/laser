use super::*;
use crate::group_bridge::*;

fn sheet(v:&mut &[u8],span:Span)->Vec<Attr>{
    let mut rows=vec![];
    while v[0]!=0{
        rows.push(Attr{name:string(v),value:expression(v,None,span),written:crate::IMPLIED,span});
    }
    take(v,1);rows
}
fn reason(reason:&[u8],at:Span)->crate::LowerError{
    crate::LowerError{id:"lower-grouped-list",message:std::str::from_utf8(reason).unwrap().into(),span:at}
}
pub(super) fn sections(style:&'static str,children:&[Node],class:ClassRows<'_>,arms:&HashSet<(u32,u8)>)->Result<Vec<Node>,LowerError>{
    let mut w=Wire::default();w.nodes(children);
    let first=bytes(82,&w);assert_eq!(first.len(),children.len());
    children.iter().zip(first).map(|(child,flag)|over(child,&mut |n|section(style,n,flag!=0,class,arms))).collect()
}
fn section(style:&str,node:&Node,first:bool,class:ClassRows<'_>,arms:&HashSet<(u32,u8)>)->Result<Node,LowerError>{
    let Node::Element{attrs,children,span,instance,..}=node else{unreachable!()};
    let span=*span;
    let mut w=Wire::default();w.node(node);
    let labels=bytes(83,&w);
    if labels[0]==b'E'{return Err(reason(&labels[1..],span))}
    let mut children=children.clone();
    for i in ids(&labels[1..]){
        if let Some(folded)=messages::fold_label(&children[i],arms){children[i]=folded;}
    }
    let mut w=Wire::default();w.nodes(&children);
    let shape=bytes(84,&w);
    match shape[0]{
        b'E'=>return Err(reason(&shape[1..],span)),
        b'S'=>{
            let stray=stray_label(&children[ids(&shape[1..]).next().unwrap()]).unwrap();
            return err("lower-grouped-list",messages::stray_message(&stray),stray.span)
        }
        b'L'=>{
            let Node::Element{tag,children,span,..}=&children[ids(&shape[1..]).next().unwrap()] else{unreachable!()};
            return err("lower-grouped-list",messages::label(tag,children),*span)
        }
        b'+'=>{},
        _=>unreachable!()
    }
    let own=class.own(attrs);
    let response=class.expand(&own);
    let classed=response.as_ref().ok().and_then(|x|x.as_ref()).map_or(&[][..],|(_,rows)|rows.as_slice());
    let flags=shape[1]+2*shape[2]+4*first as u8+8*response.is_err() as u8;
    let mut w=Wire::default();
    let p=w.start(flags,style);
    w.attrs(attrs);
    let mut spans=vec![];
    for list in [own.as_ref(),classed]{
        let i=w.start(0,"");
        for row in list{spans.push((w.pos(),row.span));let j=w.start(11,&row.name);w.expr(&row.value);w.end(j)}
        w.end(i)
    }
    w.end(p);
    let plan=bytes(85,&w);let mut v=plan.as_slice();
    match take(&mut v,1)[0]{
        b'A'=>{let at=word(&mut v);return Err(reason(v,spans.iter().find(|(p,_)|*p==at).unwrap().1))}
        b'X'=>return Err(response.err().unwrap()),
        b'+'=>{},
        _=>unreachable!()
    }
    let separated=take(&mut v,1)[0]!=0;
    let shadows=take(&mut v,1)[0]!=0;
    let mut rows=sheet(&mut v,span);
    for (a,op) in attrs.iter().zip(take(&mut v,attrs.len())){
        match op{0=>{},1=>rows.push(a.clone()),2=>rows.push(shadow::transition(a,false)),_=>unreachable!()}
    }
    rows.push(shadow::mark(false,span));
    let mut group=sheet(&mut v,span);
    if shadows{
        let authored:Vec<_>=classed.iter().chain(own.iter()).cloned().collect();
        group.extend(shadow::card(attrs,&authored));
        group.push(shadow::mark(true,span));
    }
    let end=children.len()-shape[2] as usize;
    let mut out=vec![];
    let mut label=|n:&Node|{
        let mut result=n.clone();
        let Node::Element{attrs,span,..}=&mut result else{unreachable!()};
        attrs.splice(..0,sheet(&mut v,*span));
        result
    };
    let start=shape[1] as usize;
    out.extend(children[..start].iter().map(&mut label));
    let mut body=vec![];
    for child in &children[start..end]{
        body.push(over(child,&mut |n|Ok(swipe_rows::grouped(n,&|n,swiped|row(n,separated,swiped,class))))?);
    }
    out.push(Node::Element{tag:"column".into(),positional:vec![],attrs:group,children:body,span,instance:*instance});
    out.extend(children[end..].iter().map(label));
    assert!(v.is_empty());
    let mut result=node.clone();
    if let Node::Element{attrs,children,..}=&mut result{*attrs=rows;*children=out;}
    Ok(result)
}
